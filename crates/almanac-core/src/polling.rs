use serde::{Deserialize, Serialize};

const DAY_MS: i64 = 86_400_000;
const MAX_BACKOFF_SECONDS: u64 = 21_600;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Policy {
    pub interval_seconds: u64,
    pub max_requests_per_day: usize,
}

impl Policy {
    pub fn validate(&self, minimum: u64) -> Result<(), String> {
        if !(minimum..=86_400).contains(&self.interval_seconds) {
            return Err(format!("Polling interval must be {minimum}–86400 seconds"));
        }
        if !(1..=10_000).contains(&self.max_requests_per_day) {
            return Err("Polling request budget must be 1–10000 per rolling day".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Budget {
    pub attempts: Vec<i64>,
    pub next_attempt_ms: i64,
    pub failures: u32,
}

impl Budget {
    pub fn try_claim(&mut self, now_ms: i64, policy: &Policy) -> bool {
        if policy.validate(30).is_err() {
            return false;
        }
        self.attempts
            .retain(|at| *at > now_ms.saturating_sub(DAY_MS));
        if self.attempts.len() > policy.max_requests_per_day {
            // Keep the newest attempts when a saved budget is reduced.
            self.attempts.sort_unstable();
            self.attempts
                .drain(..self.attempts.len() - policy.max_requests_per_day);
        }
        if now_ms < self.next_attempt_ms {
            return false;
        }
        if self.attempts.len() >= policy.max_requests_per_day {
            if let Some(oldest) = self.attempts.iter().min() {
                self.next_attempt_ms = self.next_attempt_ms.max(oldest.saturating_add(DAY_MS));
            }
            return false;
        }
        self.attempts.push(now_ms);
        self.next_attempt_ms = after(now_ms, policy.interval_seconds);
        true
    }

    pub fn success(&mut self, now_ms: i64, policy: &Policy) {
        self.failures = 0;
        self.next_attempt_ms = self
            .next_attempt_ms
            .max(after(now_ms, policy.interval_seconds));
    }

    pub fn failure(&mut self, now_ms: i64, policy: &Policy, retry_after_seconds: Option<u64>) {
        self.failures = self.failures.saturating_add(1);
        let multiplier = 1_u64 << self.failures.saturating_sub(1).min(20);
        let backoff = policy
            .interval_seconds
            .saturating_mul(multiplier)
            .min(MAX_BACKOFF_SECONDS);
        let delay = policy
            .interval_seconds
            .max(backoff)
            .max(retry_after_seconds.unwrap_or(0));
        self.next_attempt_ms = self.next_attempt_ms.max(after(now_ms, delay));
    }
}

fn after(now_ms: i64, seconds: u64) -> i64 {
    now_ms.saturating_add(
        i64::try_from(seconds)
            .unwrap_or(i64::MAX)
            .saturating_mul(1000),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_700_000_000_000;
    fn ordinary(limit: usize) -> Policy {
        Policy {
            interval_seconds: 1800,
            max_requests_per_day: limit,
        }
    }

    #[test]
    fn policy_validation_enforces_provider_minimums() {
        let mut policy = ordinary(48);
        assert!(policy.validate(900).is_ok());
        policy.interval_seconds = 30;
        assert!(policy.validate(30).is_ok());
        assert!(policy.validate(900).is_err());
        policy.interval_seconds = 29;
        assert!(policy.validate(30).is_err());
        policy.interval_seconds = 900;
        assert!(policy.validate(900).is_ok());
        policy.interval_seconds = 899;
        assert!(policy.validate(900).is_err());
        policy.interval_seconds = 86_400;
        assert!(policy.validate(900).is_ok());
        policy.interval_seconds = 86_401;
        assert!(policy.validate(30).is_err());
        policy.interval_seconds = 1800;
        for limit in [0, 10_001] {
            policy.max_requests_per_day = limit;
            assert!(policy.validate(900).is_err());
            assert!(!Budget::default().try_claim(NOW, &policy));
        }
        policy.max_requests_per_day = 10_000;
        assert!(policy.validate(900).is_ok());
    }

    #[test]
    fn claim_reserves_cadence_before_any_response_or_restart() {
        let policy = ordinary(2);
        let mut budget = Budget::default();
        assert!(budget.try_claim(NOW, &policy));
        assert_eq!(budget.next_attempt_ms, NOW + 1_800_000);
        assert!(!budget.try_claim(NOW + 1_799_999, &policy));
        assert_eq!(budget.attempts, vec![NOW]);
        let saved = serde_json::to_string(&budget).unwrap();
        let mut restored: Budget = serde_json::from_str(&saved).unwrap();
        assert_eq!(restored, budget);
        assert!(!restored.try_claim(NOW + 1_799_999, &policy));
        assert!(restored.try_claim(NOW + 1_800_000, &policy));
        let mut restored: Budget =
            serde_json::from_str(&serde_json::to_string(&restored).unwrap()).unwrap();
        assert!(!restored.try_claim(NOW + 3_600_000, &policy));
        assert_eq!(restored.attempts.len(), 2);
        assert_eq!(restored.next_attempt_ms, NOW + DAY_MS);
        assert!(restored.try_claim(NOW + DAY_MS, &policy));
        assert_eq!(restored.attempts, vec![NOW + 1_800_000, NOW + DAY_MS]);
    }

    #[test]
    fn rolling_window_expires_exactly_at_twenty_four_hours() {
        let policy = ordinary(2);
        let mut budget = Budget {
            attempts: vec![NOW - DAY_MS, NOW - DAY_MS + 1],
            ..Budget::default()
        };
        assert!(budget.try_claim(NOW, &policy));
        assert_eq!(budget.attempts, vec![NOW - DAY_MS + 1, NOW]);
    }

    #[test]
    fn reducing_budget_keeps_newest_attempts_and_stays_bounded() {
        let policy = ordinary(2);
        let mut budget = Budget {
            attempts: vec![NOW - 100, NOW - 300, NOW - 200],
            ..Budget::default()
        };
        assert!(!budget.try_claim(NOW, &policy));
        assert_eq!(budget.attempts, vec![NOW - 200, NOW - 100]);
        assert!(!budget.try_claim(NOW + DAY_MS - 201, &policy));
        assert!(budget.try_claim(NOW + DAY_MS - 200, &policy));
        assert_eq!(budget.attempts.len(), 2);
    }

    #[test]
    fn failures_back_off_but_never_beat_the_cadence() {
        let policy = ordinary(48);
        let mut budget = Budget::default();
        assert!(budget.try_claim(NOW, &policy));
        budget.failure(NOW + 1000, &policy, Some(1));
        assert_eq!(budget.next_attempt_ms, NOW + 1_801_000);
        assert!(!budget.try_claim(NOW + 1_800_000, &policy));
        let now = budget.next_attempt_ms;
        assert!(budget.try_claim(now, &policy));
        budget.failure(now, &policy, None);
        assert_eq!(budget.next_attempt_ms, now + 3_600_000);
        for _ in 0..40 {
            let now = budget.next_attempt_ms;
            budget.failure(now, &policy, None);
            assert!(budget.next_attempt_ms - now <= MAX_BACKOFF_SECONDS as i64 * 1000);
        }
        let now = budget.next_attempt_ms;
        budget.success(now, &policy);
        assert_eq!(budget.failures, 0);
        assert_eq!(budget.next_attempt_ms, now + 1_800_000);
    }

    #[test]
    fn retry_after_can_exceed_backoff_cap_and_long_cadence_is_preserved() {
        let mut budget = Budget::default();
        budget.failure(NOW, &ordinary(48), Some(86_400));
        assert_eq!(budget.next_attempt_ms, NOW + DAY_MS);
        let policy = Policy {
            interval_seconds: 86_400,
            max_requests_per_day: 1,
        };
        budget.failure(NOW, &policy, None);
        assert_eq!(budget.next_attempt_ms, NOW + DAY_MS);
        budget.failure(NOW, &policy, Some(u64::MAX));
        assert_eq!(budget.next_attempt_ms, i64::MAX);
    }

    #[test]
    fn clock_rollback_cannot_open_the_claim_gate_early() {
        let policy = ordinary(48);
        let mut budget = Budget::default();
        assert!(budget.try_claim(NOW, &policy));
        budget.failure(NOW - DAY_MS, &policy, None);
        budget.success(NOW - DAY_MS, &policy);
        assert_eq!(budget.next_attempt_ms, NOW + 1_800_000);
        assert!(!budget.try_claim(NOW - DAY_MS, &policy));
        assert_eq!(budget.attempts, vec![NOW]);
    }
}
