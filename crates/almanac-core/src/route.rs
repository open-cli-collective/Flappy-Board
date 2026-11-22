use crate::{
    model::Interrupt,
    providers::{read_response, ProviderError},
};
use chrono::{DateTime, Utc};
use flate2::read::MultiGzDecoder;
use reqwest::Client;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};

pub const ROUTE_SOURCE: &str = "https://github.com/adsblol/vrs-standing-data";
pub const ROUTE_LICENSE: &str =
    "CC0-1.0 (VRS standing data; aircraft positions remain ADSB.lol ODbL)";
pub const MAX_CACHE_AGE_MS: i64 = 7 * 24 * 60 * 60 * 1000;
const RELEASE_API: &str = "https://api.github.com/repos/adsblol/vrs-standing-data/releases/latest";
const MAX_METADATA_BYTES: usize = 512 * 1024;
const MAX_ROUTES_GZIP_BYTES: usize = 16 * 1024 * 1024;
const MAX_AIRPORTS_GZIP_BYTES: usize = 4 * 1024 * 1024;
const MAX_ROUTES_CSV_BYTES: u64 = 64 * 1024 * 1024;
const MAX_AIRPORTS_CSV_BYTES: u64 = 16 * 1024 * 1024;
const MAX_ROUTE_ROWS: usize = 2_000_000;
const MAX_AIRPORT_ROWS: usize = 100_000;
const EARTH_RADIUS_NM: f64 = 6_371_000.0 / 1852.0;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RouteQuery {
    pub event_id: String,
    pub callsign: String,
    pub latitude: f64,
    pub longitude: f64,
}

/// VRS standing data is a listed route, not a verified live flight plan.
/// Endpoint coordinates let cached results be checked against each new observation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ListedRoute {
    pub origin: String,
    pub destination: String,
    pub origin_latitude: f64,
    pub origin_longitude: f64,
    pub destination_latitude: f64,
    pub destination_longitude: f64,
}

impl ListedRoute {
    pub fn plausible_for(&self, query: &RouteQuery) -> bool {
        if !valid_point(query.latitude, query.longitude)
            || !valid_point(self.origin_latitude, self.origin_longitude)
            || !valid_point(self.destination_latitude, self.destination_longitude)
            || airport_code(&self.origin).is_none()
            || airport_code(&self.destination).is_none()
        {
            return false;
        }
        let direct = distance_nm(
            self.origin_latitude,
            self.origin_longitude,
            self.destination_latitude,
            self.destination_longitude,
        );
        let via_aircraft = distance_nm(
            self.origin_latitude,
            self.origin_longitude,
            query.latitude,
            query.longitude,
        ) + distance_nm(
            query.latitude,
            query.longitude,
            self.destination_latitude,
            self.destination_longitude,
        );
        // This geographic check cannot confirm a flight plan or its direction of travel.
        via_aircraft <= direct * 1.15 + 50.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteCacheMetadata {
    pub release_id: u64,
    pub release_tag: String,
    pub published_at_ms: i64,
    pub fetched_at_ms: i64,
    pub checked_at_ms: i64,
    /// Indexed two-airport listings with usable endpoints, not all upstream rows.
    pub route_count: u64,
    pub airport_count: u64,
}

impl RouteCacheMetadata {
    pub fn is_fresh(&self, now_ms: i64) -> bool {
        self.published_at_ms <= now_ms.saturating_add(300_000)
            && now_ms.saturating_sub(self.published_at_ms) <= MAX_CACHE_AGE_MS
    }
}

/// Separate WAL database: refresh imports cannot lock the scheduler's history database.
#[derive(Clone, Debug)]
pub struct RouteCache {
    path: PathBuf,
}

impl RouteCache {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        if path.as_os_str().is_empty() || path == Path::new(":memory:") {
            return Err("The route cache needs a persistent database path.".into());
        }
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let cache = Self {
            path: path.to_owned(),
        };
        let db = cache.connection(false)?;
        db.execute_batch("PRAGMA journal_mode=WAL;
            CREATE TABLE IF NOT EXISTS route_metadata (id INTEGER PRIMARY KEY CHECK(id=1), value TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS airports (code TEXT PRIMARY KEY, display_code TEXT NOT NULL, latitude REAL NOT NULL, longitude REAL NOT NULL) WITHOUT ROWID;
            CREATE TABLE IF NOT EXISTS routes (callsign TEXT PRIMARY KEY, origin TEXT NOT NULL, destination TEXT NOT NULL) WITHOUT ROWID;")
            .map_err(|e| e.to_string())?;
        Ok(cache)
    }

    fn connection(&self, read_only: bool) -> Result<Connection, String> {
        let flags = if read_only {
            OpenFlags::SQLITE_OPEN_READ_ONLY
        } else {
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE
        };
        let db = Connection::open_with_flags(&self.path, flags).map_err(|e| e.to_string())?;
        db.busy_timeout(Duration::from_secs(2))
            .map_err(|e| e.to_string())?;
        Ok(db)
    }

    pub fn metadata(&self) -> Result<Option<RouteCacheMetadata>, String> {
        read_metadata(&self.connection(true)?)
    }

    pub fn lookup(&self, queries: &[RouteQuery]) -> Result<HashMap<String, ListedRoute>, String> {
        self.lookup_at(queries, Utc::now().timestamp_millis())
    }

    fn lookup_at(
        &self,
        queries: &[RouteQuery],
        now_ms: i64,
    ) -> Result<HashMap<String, ListedRoute>, String> {
        let mut db = self.connection(true)?;
        // One snapshot keeps metadata freshness and route rows consistent during a refresh.
        let tx = db.transaction().map_err(|e| e.to_string())?;
        if !read_metadata(&tx)?.is_some_and(|metadata| metadata.is_fresh(now_ms)) {
            return Ok(HashMap::new());
        }
        let mut statement = tx.prepare("SELECT a.display_code, b.display_code, a.latitude, a.longitude, b.latitude, b.longitude
            FROM routes r JOIN airports a ON a.code=r.origin JOIN airports b ON b.code=r.destination WHERE r.callsign=?1")
            .map_err(|e| e.to_string())?;
        let mut found = HashMap::new();
        for query in queries {
            if !valid_callsign(&query.callsign) || !valid_point(query.latitude, query.longitude) {
                continue;
            }
            let route = statement
                .query_row([&query.callsign], |row| {
                    Ok(ListedRoute {
                        origin: row.get(0)?,
                        destination: row.get(1)?,
                        origin_latitude: row.get(2)?,
                        origin_longitude: row.get(3)?,
                        destination_latitude: row.get(4)?,
                        destination_longitude: row.get(5)?,
                    })
                })
                .optional()
                .map_err(|e| e.to_string())?;
            if let Some(route) = route.filter(|route| route.plausible_for(query)) {
                found.insert(query.callsign.clone(), route);
            }
        }
        Ok(found)
    }

    pub fn refresh_request(&self) -> RouteRefreshRequest {
        RouteRefreshRequest {
            cache: self.clone(),
        }
    }

    fn mark_checked(
        &self,
        release: &Release,
        now_ms: i64,
    ) -> Result<Option<RouteCacheMetadata>, String> {
        let mut db = self.connection(false)?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        let Some(mut metadata) = read_metadata(&tx)? else {
            return Ok(None);
        };
        if metadata.release_id != release.id || metadata.release_tag != release.tag_name {
            return Ok(None);
        }
        metadata.checked_at_ms = now_ms.max(metadata.checked_at_ms);
        write_metadata(&tx, &metadata)?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(Some(metadata))
    }

    fn install(
        &self,
        release: &Release,
        routes_gzip: &[u8],
        airports_gzip: &[u8],
        now_ms: i64,
    ) -> Result<RouteCacheMetadata, String> {
        let mut db = self.connection(false)?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        if read_metadata(&tx)?
            .is_some_and(|old| old.published_at_ms > release.published_at_ms().unwrap_or(0))
        {
            return Err("VRS returned an older snapshot; the current cache was retained.".into());
        }
        tx.execute_batch("DELETE FROM routes; DELETE FROM airports;")
            .map_err(|e| e.to_string())?;
        import_airports(&tx, airports_gzip)?;
        import_routes(&tx, routes_gzip)?;
        // Missing endpoint metadata means unknown, never an invented airport or route.
        tx.execute("DELETE FROM routes WHERE NOT EXISTS (SELECT 1 FROM airports WHERE code=routes.origin) OR NOT EXISTS (SELECT 1 FROM airports WHERE code=routes.destination)", [])
            .map_err(|e| e.to_string())?;
        let airport_count: u64 = tx
            .query_row("SELECT count(*) FROM airports", [], |row| row.get(0))
            .map_err(|e| e.to_string())?;
        let route_count: u64 = tx
            .query_row("SELECT count(*) FROM routes", [], |row| row.get(0))
            .map_err(|e| e.to_string())?;
        if airport_count == 0 || route_count == 0 {
            return Err(
                "VRS snapshot had no usable routes or airports; the previous cache was retained."
                    .into(),
            );
        }
        let metadata = RouteCacheMetadata {
            release_id: release.id,
            release_tag: release.tag_name.clone(),
            published_at_ms: release.published_at_ms()?,
            fetched_at_ms: now_ms,
            checked_at_ms: now_ms,
            route_count,
            airport_count,
        };
        write_metadata(&tx, &metadata)?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(metadata)
    }
}

fn read_metadata(db: &Connection) -> Result<Option<RouteCacheMetadata>, String> {
    let value: Option<String> = db
        .query_row("SELECT value FROM route_metadata WHERE id=1", [], |row| {
            row.get(0)
        })
        .optional()
        .map_err(|e| e.to_string())?;
    value
        .map(|value| {
            serde_json::from_str(&value).map_err(|e| format!("Invalid route cache metadata: {e}"))
        })
        .transpose()
}

fn write_metadata(db: &Connection, metadata: &RouteCacheMetadata) -> Result<(), String> {
    db.execute("INSERT INTO route_metadata(id,value) VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET value=excluded.value",
        [serde_json::to_string(metadata).map_err(|e| e.to_string())?]).map_err(|e| e.to_string())?;
    Ok(())
}

#[derive(Clone, Debug)]
pub struct RouteRefreshRequest {
    cache: RouteCache,
}

impl RouteRefreshRequest {
    /// One release check, then at most two immutable assets. No retries or location data.
    /// The caller reserves three request slots before calling outside its runtime mutex.
    pub async fn run(self, client: &Client) -> Result<RouteCacheMetadata, ProviderError> {
        let bytes = download(client, RELEASE_API, MAX_METADATA_BYTES).await?;
        let now_ms = Utc::now().timestamp_millis();
        let release = parse_release(&bytes, now_ms)?;
        let cache = self.cache.clone();
        let checked_release = release.clone();
        if let Some(metadata) =
            tokio::task::spawn_blocking(move || cache.mark_checked(&checked_release, now_ms))
                .await
                .map_err(|_| "VRS cache check was interrupted.")??
        {
            return Ok(metadata);
        }
        let routes = download(
            client,
            &release.asset("routes.csv.gz", MAX_ROUTES_GZIP_BYTES)?,
            MAX_ROUTES_GZIP_BYTES,
        )
        .await?;
        let airports = download(
            client,
            &release.asset("airports.csv.gz", MAX_AIRPORTS_GZIP_BYTES)?,
            MAX_AIRPORTS_GZIP_BYTES,
        )
        .await?;
        tokio::task::spawn_blocking(move || {
            self.cache
                .install(&release, &routes, &airports, Utc::now().timestamp_millis())
        })
        .await
        .map_err(|_| ProviderError::from("VRS cache import was interrupted."))?
        .map_err(ProviderError::from)
    }
}

async fn download(client: &Client, url: &str, limit: usize) -> Result<Vec<u8>, ProviderError> {
    let response = client
        .get(url)
        .header(
            reqwest::header::USER_AGENT,
            "FlappyBoard/0.1 (local VRS route cache)",
        )
        .timeout(Duration::from_secs(90))
        .send()
        .await
        .map_err(|_| "VRS snapshot could not be downloaded; the previous cache was retained.")?;
    read_response(response, limit).await
}

#[derive(Clone, Debug, Deserialize)]
struct Release {
    id: u64,
    tag_name: String,
    published_at: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<ReleaseAsset>,
}

#[derive(Clone, Debug, Deserialize)]
struct ReleaseAsset {
    name: String,
    size: u64,
    browser_download_url: String,
}

impl Release {
    fn published_at_ms(&self) -> Result<i64, String> {
        DateTime::parse_from_rfc3339(&self.published_at)
            .map(|date| date.timestamp_millis())
            .map_err(|_| "VRS release has an invalid publication time.".into())
    }

    fn asset(&self, name: &str, limit: usize) -> Result<String, String> {
        let matches: Vec<_> = self
            .assets
            .iter()
            .filter(|asset| asset.name == name)
            .collect();
        let [asset] = matches.as_slice() else {
            return Err(format!("VRS release must contain exactly one {name}."));
        };
        let expected = format!(
            "https://github.com/adsblol/vrs-standing-data/releases/download/{}/{name}",
            self.tag_name
        );
        if asset.browser_download_url != expected || asset.size == 0 || asset.size > limit as u64 {
            return Err(format!("VRS release {name} has an invalid URL or size."));
        }
        Ok(expected)
    }
}

fn parse_release(bytes: &[u8], now_ms: i64) -> Result<Release, String> {
    if bytes.len() > MAX_METADATA_BYTES {
        return Err("VRS release metadata exceeded its size limit.".into());
    }
    let release: Release =
        serde_json::from_slice(bytes).map_err(|_| "VRS returned invalid release metadata.")?;
    if release.id == 0
        || release.draft
        || release.prerelease
        || release.tag_name.is_empty()
        || release.tag_name.len() > 128
        || !release
            .tag_name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
    {
        return Err("VRS returned an invalid release identity.".into());
    }
    let published = release.published_at_ms()?;
    if published > now_ms.saturating_add(300_000)
        || now_ms.saturating_sub(published) > MAX_CACHE_AGE_MS
    {
        return Err("VRS latest release is too old or has a future publication time.".into());
    }
    release.asset("routes.csv.gz", MAX_ROUTES_GZIP_BYTES)?;
    release.asset("airports.csv.gz", MAX_AIRPORTS_GZIP_BYTES)?;
    Ok(release)
}

#[derive(Deserialize)]
struct AirportRow {
    #[serde(rename = "Code")]
    code: String,
    #[serde(rename = "ICAO")]
    icao: String,
    #[serde(rename = "IATA")]
    iata: String,
    #[serde(rename = "Latitude")]
    latitude: Option<f64>,
    #[serde(rename = "Longitude")]
    longitude: Option<f64>,
}

#[derive(Deserialize)]
struct RouteRow {
    #[serde(rename = "Callsign")]
    callsign: String,
    #[serde(rename = "AirportCodes")]
    airports: String,
}

fn gzip_csv(
    bytes: &[u8],
    limit: u64,
) -> Result<csv::Reader<std::io::Take<MultiGzDecoder<&[u8]>>>, String> {
    if !bytes.starts_with(&[0x1f, 0x8b]) {
        return Err("VRS asset was not a gzip file.".into());
    }
    Ok(csv::Reader::from_reader(
        MultiGzDecoder::new(bytes).take(limit + 1),
    ))
}

fn import_airports(db: &Connection, bytes: &[u8]) -> Result<(), String> {
    if bytes.len() > MAX_AIRPORTS_GZIP_BYTES {
        return Err("VRS airport download exceeded its size limit.".into());
    }
    let mut reader = gzip_csv(bytes, MAX_AIRPORTS_CSV_BYTES)?;
    let mut insert = db
        .prepare("INSERT INTO airports(code,display_code,latitude,longitude) VALUES(?1,?2,?3,?4)")
        .map_err(|e| e.to_string())?;
    for (index, row) in reader.deserialize::<AirportRow>().enumerate() {
        if index >= MAX_AIRPORT_ROWS {
            return Err("VRS airport row limit exceeded.".into());
        }
        let row = row.map_err(|e| format!("Invalid VRS airport CSV: {e}"))?;
        if airport_code(&row.code).is_none() {
            return Err("VRS airport has an invalid code.".into());
        }
        let (Some(latitude), Some(longitude)) = (row.latitude, row.longitude) else {
            continue;
        };
        if !valid_point(latitude, longitude) {
            return Err("VRS airport has invalid coordinates.".into());
        }
        let display = airport_code(&row.iata)
            .filter(|code| code.len() == 3)
            .or_else(|| airport_code(&row.icao).filter(|code| code.len() == 4))
            .unwrap_or_else(|| row.code.clone());
        insert
            .execute(params![row.code, display, latitude, longitude])
            .map_err(|e| e.to_string())?;
    }
    if reader.into_inner().limit() == 0 {
        return Err("VRS airport CSV exceeded its expanded size limit.".into());
    }
    Ok(())
}

fn import_routes(db: &Connection, bytes: &[u8]) -> Result<(), String> {
    if bytes.len() > MAX_ROUTES_GZIP_BYTES {
        return Err("VRS route download exceeded its size limit.".into());
    }
    let mut reader = gzip_csv(bytes, MAX_ROUTES_CSV_BYTES)?;
    let mut insert = db
        .prepare("INSERT INTO routes(callsign,origin,destination) VALUES(?1,?2,?3)")
        .map_err(|e| e.to_string())?;
    for (index, row) in reader.deserialize::<RouteRow>().enumerate() {
        if index >= MAX_ROUTE_ROWS {
            return Err("VRS route row limit exceeded.".into());
        }
        let row = row.map_err(|e| format!("Invalid VRS route CSV: {e}"))?;
        if !valid_callsign(&row.callsign) {
            return Err("VRS route has an invalid callsign.".into());
        }
        let mut airports = row.airports.split('-');
        let (Some(origin), Some(destination), None) =
            (airports.next(), airports.next(), airports.next())
        else {
            continue;
        };
        if airport_code(origin).is_none() || airport_code(destination).is_none() {
            continue;
        }
        insert
            .execute(params![row.callsign, origin, destination])
            .map_err(|e| e.to_string())?;
    }
    if reader.into_inner().limit() == 0 {
        return Err("VRS route CSV exceeded its expanded size limit.".into());
    }
    Ok(())
}

fn valid_callsign(callsign: &str) -> bool {
    !callsign.is_empty()
        && callsign.len() <= 16
        && callsign
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
}

fn airport_code(code: &str) -> Option<String> {
    ((3..=4).contains(&code.len())
        && code
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit()))
    .then(|| code.to_owned())
}

fn valid_point(latitude: f64, longitude: f64) -> bool {
    latitude.is_finite()
        && (-90.0..=90.0).contains(&latitude)
        && longitude.is_finite()
        && (-180.0..=180.0).contains(&longitude)
}

fn distance_nm(latitude_a: f64, longitude_a: f64, latitude_b: f64, longitude_b: f64) -> f64 {
    let lat_a = latitude_a.to_radians();
    let lat_b = latitude_b.to_radians();
    let delta_lat = lat_b - lat_a;
    let delta_lon = (longitude_b - longitude_a).to_radians();
    let haversine = ((delta_lat / 2.0).sin().powi(2)
        + lat_a.cos() * lat_b.cos() * (delta_lon / 2.0).sin().powi(2))
    .clamp(0.0, 1.0);
    2.0 * EARTH_RADIUS_NM * haversine.sqrt().atan2((1.0 - haversine).sqrt())
}

/// Enrich source cards before aircraft::fit_card. Event IDs, never displayed text, bind queries.
pub fn enrich_aircraft(
    events: &mut [Interrupt],
    queries: &[RouteQuery],
    routes: &HashMap<String, ListedRoute>,
) {
    let by_event: HashMap<&str, &RouteQuery> = queries
        .iter()
        .map(|query| (query.event_id.as_str(), query))
        .collect();
    for event in events {
        if let Some(observation) = event.aircraft.as_mut() {
            observation.listed_route = None;
        }
        for part in &mut event.card.parts {
            part.lines.retain(|line| !line.starts_with("LISTED "));
        }
        let Some(query) = by_event.get(event.event_id.as_str()) else {
            continue;
        };
        let Some(route) = routes
            .get(&query.callsign)
            .filter(|route| route.plausible_for(query))
        else {
            continue;
        };
        if let Some(observation) = event.aircraft.as_mut() {
            observation.listed_route = Some(route.clone());
        }
        let Some(part) = event.card.parts.first_mut() else {
            continue;
        };
        if part.lines.len() < 2 {
            continue;
        }
        // The first line is the aircraft's identity; the route reads best right under it.
        // Fitting happens after enrichment.
        let line = format!("LISTED {} → {}", route.origin, route.destination);
        if !part.lines.contains(&line) {
            part.lines.insert(1.min(part.lines.len()), line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Card, InterruptKind, Message};
    use flate2::{write::GzEncoder, Compression};
    use serde_json::json;
    use std::{
        io::Write,
        sync::atomic::{AtomicU64, Ordering},
    };

    const NOW: i64 = 1_700_000_000_000;
    const AIRPORTS: &str = "\u{feff}Code,Name,ICAO,IATA,Location,CountryISO2,Latitude,Longitude,AltitudeFeet\nKJFK,\"Kennedy, International\",KJFK,JFK,New York,US,40.639801,-73.7789,13\nKLAX,Los Angeles,KLAX,LAX,Los Angeles,US,33.942501,-118.407997,125\nSHC,Shire,,SHC,Shire,ET,14.0781,38.2725,0\n";
    const ROUTES: &str = "\u{feff}Callsign,Code,Number,AirlineCode,AirportCodes\nAAL1,AAL,1,AAL,KJFK-KLAX\nMULTI1,MULTI,1,MULTI,KJFK-KLAX-SHC\nMISSING1,MISSING,1,MISSING,KJFK-XXXX\nUNKNOWN1,UNKNOWN,1,UNKNOWN,unknown\n";

    struct TestCache(RouteCache);
    impl TestCache {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "flappy-vrs-{}-{}.sqlite3",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            Self(RouteCache::open(path).unwrap())
        }
    }
    impl Drop for TestCache {
        fn drop(&mut self) {
            for suffix in ["", "-wal", "-shm"] {
                let _ = std::fs::remove_file(format!("{}{suffix}", self.0.path.display()));
            }
        }
    }
    fn gzip(bytes: &[u8]) -> Vec<u8> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(bytes).unwrap();
        encoder.finish().unwrap()
    }
    fn query() -> RouteQuery {
        RouteQuery {
            event_id: "abc123".into(),
            callsign: "AAL1".into(),
            latitude: 40.0,
            longitude: -90.0,
        }
    }
    fn release(id: u64, published_ms: i64) -> Release {
        Release { id, tag_name: id.to_string(), published_at: DateTime::from_timestamp_millis(published_ms).unwrap().to_rfc3339(),
            draft: false, prerelease: false, assets: ["routes.csv.gz", "airports.csv.gz"].into_iter().map(|name| ReleaseAsset {
                name: name.into(), size: 100,
                browser_download_url: format!("https://github.com/adsblol/vrs-standing-data/releases/download/{id}/{name}"),
            }).collect() }
    }
    fn installed() -> TestCache {
        let cache = TestCache::new();
        cache
            .0
            .install(
                &release(1, NOW),
                &gzip(ROUTES.as_bytes()),
                &gzip(AIRPORTS.as_bytes()),
                NOW,
            )
            .unwrap();
        cache
    }

    #[test]
    fn bom_quoted_csv_is_indexed_and_only_two_known_airports_are_returned() {
        let cache = installed();
        let metadata = cache.0.metadata().unwrap().unwrap();
        assert_eq!((metadata.route_count, metadata.airport_count), (1, 3));
        let found = cache.0.lookup_at(&[query()], NOW).unwrap();
        assert_eq!(
            (&found["AAL1"].origin, &found["AAL1"].destination),
            (&"JFK".to_string(), &"LAX".to_string())
        );
        let absent: Vec<_> = ["MULTI1", "MISSING1", "UNKNOWN1", "ABSENT"]
            .into_iter()
            .map(|callsign| RouteQuery {
                callsign: callsign.into(),
                ..query()
            })
            .collect();
        assert!(cache.0.lookup_at(&absent, NOW).unwrap().is_empty());
        let mut far = query();
        far.latitude = -35.0;
        far.longitude = 150.0;
        assert!(cache.0.lookup_at(&[far], NOW).unwrap().is_empty());
    }

    #[test]
    fn failed_import_keeps_every_previous_row_and_metadata() {
        let cache = installed();
        let before = cache.0.metadata().unwrap();
        let malformed = b"Callsign,AirportCodes\nNEW1,KJFK-KLAX\nBROKEN,KJFK-KLAX,extra\n";
        assert!(cache
            .0
            .install(
                &release(2, NOW + 1),
                &gzip(malformed),
                &gzip(AIRPORTS.as_bytes()),
                NOW + 1
            )
            .is_err());
        assert_eq!(cache.0.metadata().unwrap(), before);
        assert!(cache
            .0
            .lookup_at(&[query()], NOW)
            .unwrap()
            .contains_key("AAL1"));
        let new = RouteQuery {
            callsign: "NEW1".into(),
            ..query()
        };
        assert!(cache.0.lookup_at(&[new], NOW).unwrap().is_empty());
        let mut truncated = gzip(ROUTES.as_bytes());
        truncated.truncate(truncated.len() - 5);
        assert!(cache
            .0
            .install(
                &release(2, NOW + 1),
                &truncated,
                &gzip(AIRPORTS.as_bytes()),
                NOW + 1
            )
            .is_err());
        assert_eq!(cache.0.metadata().unwrap(), before);
    }

    #[test]
    fn invalid_coordinates_duplicate_keys_and_empty_snapshots_do_not_replace_cache() {
        let cache = installed();
        let before = cache.0.metadata().unwrap();
        for bad in [
            AIRPORTS.replace("40.639801", "91"),
            AIRPORTS.replace("40.639801", "NaN"),
            format!("{AIRPORTS}KJFK,Duplicate,KJFK,JFK,New York,US,40,-73,0\n"),
        ] {
            assert!(cache
                .0
                .install(
                    &release(2, NOW + 1),
                    &gzip(ROUTES.as_bytes()),
                    &gzip(bad.as_bytes()),
                    NOW + 1
                )
                .is_err());
            assert_eq!(cache.0.metadata().unwrap(), before);
        }
        for bad in [
            "Callsign,AirportCodes\n",
            "Callsign,AirportCodes\nBAD/URL,KJFK-KLAX\n",
            "Callsign,AirportCodes\nAAL1,KJFK-KLAX\nAAL1,KJFK-KLAX\n",
        ] {
            assert!(cache
                .0
                .install(
                    &release(2, NOW + 1),
                    &gzip(bad.as_bytes()),
                    &gzip(AIRPORTS.as_bytes()),
                    NOW + 1
                )
                .is_err());
            assert_eq!(cache.0.metadata().unwrap(), before);
        }
    }

    #[test]
    fn endpoint_codes_fall_back_to_icao_then_source_code() {
        let cache = TestCache::new();
        let airports = AIRPORTS.replace("KJFK,JFK,", "KJFK,,");
        cache
            .0
            .install(
                &release(1, NOW),
                &gzip(b"Callsign,AirportCodes\nAAL1,KJFK-KLAX\nETH1,SHC-SHC\n"),
                &gzip(airports.as_bytes()),
                NOW,
            )
            .unwrap();
        assert_eq!(
            cache.0.lookup_at(&[query()], NOW).unwrap()["AAL1"].origin,
            "KJFK"
        );
        let shire = RouteQuery {
            callsign: "ETH1".into(),
            latitude: 14.0781,
            longitude: 38.2725,
            ..query()
        };
        assert_eq!(
            cache.0.lookup_at(&[shire], NOW).unwrap()["ETH1"].origin,
            "SHC"
        );
    }

    #[test]
    fn stale_cache_is_retained_for_diagnosis_but_never_used_for_enrichment() {
        let cache = installed();
        assert!(cache
            .0
            .lookup_at(&[query()], NOW + MAX_CACHE_AGE_MS)
            .unwrap()
            .contains_key("AAL1"));
        assert!(cache
            .0
            .lookup_at(&[query()], NOW + MAX_CACHE_AGE_MS + 1)
            .unwrap()
            .is_empty());
        assert!(cache
            .0
            .lookup_at(&[query()], NOW - 300_001)
            .unwrap()
            .is_empty());
        assert!(cache.0.metadata().unwrap().is_some());
        assert!(cache
            .0
            .install(
                &release(2, NOW - 1),
                &gzip(ROUTES.as_bytes()),
                &gzip(AIRPORTS.as_bytes()),
                NOW + 1
            )
            .is_err());
        assert_eq!(cache.0.metadata().unwrap().unwrap().release_id, 1);
    }

    #[test]
    fn unchanged_release_only_updates_check_time() {
        let cache = installed();
        let before = cache.0.metadata().unwrap().unwrap();
        let checked = cache
            .0
            .mark_checked(&release(1, NOW), NOW + 1_000)
            .unwrap()
            .unwrap();
        assert_eq!(checked.fetched_at_ms, before.fetched_at_ms);
        assert_eq!(checked.published_at_ms, before.published_at_ms);
        assert_eq!(checked.checked_at_ms, NOW + 1_000);
        assert_eq!(checked.route_count, 1);
        assert!(cache
            .0
            .mark_checked(&release(2, NOW + 1), NOW + 2_000)
            .unwrap()
            .is_none());
    }

    #[test]
    fn asset_bounds_and_gzip_integrity_are_checked() {
        assert!(gzip_csv(b"not gzip", 32).is_err());
        let compressed = gzip(&[b'a'; 64]);
        let mut reader = gzip_csv(&compressed, 32).unwrap();
        for row in reader.records() {
            let _ = row;
        }
        assert_eq!(reader.into_inner().limit(), 0);
        let cache = installed();
        assert!(import_airports(
            &cache.0.connection(false).unwrap(),
            &vec![0; MAX_AIRPORTS_GZIP_BYTES + 1]
        )
        .is_err());
    }

    #[test]
    fn release_requires_fresh_published_snapshot_and_exact_same_release_asset_urls() {
        let good = json!({"id":1,"tag_name":"1","published_at":release(1,NOW).published_at,"draft":false,"prerelease":false,"assets":[
            {"name":"routes.csv.gz","size":100,"browser_download_url":"https://github.com/adsblol/vrs-standing-data/releases/download/1/routes.csv.gz"},
            {"name":"airports.csv.gz","size":100,"browser_download_url":"https://github.com/adsblol/vrs-standing-data/releases/download/1/airports.csv.gz"}
        ]});
        assert!(parse_release(&serde_json::to_vec(&good).unwrap(), NOW).is_ok());
        for (field, value) in [
            ("draft", json!(true)),
            ("prerelease", json!(true)),
            ("tag_name", json!("../other")),
            (
                "published_at",
                json!(release(1, NOW - MAX_CACHE_AGE_MS - 1).published_at),
            ),
            (
                "published_at",
                json!(release(1, NOW + 300_001).published_at),
            ),
        ] {
            let mut bad = good.clone();
            bad[field] = value;
            assert!(parse_release(&serde_json::to_vec(&bad).unwrap(), NOW).is_err());
        }
        for url in [
            "https://example.com/routes.csv.gz",
            "https://github.com/adsblol/vrs-standing-data/releases/download/2/routes.csv.gz",
            "http://github.com/adsblol/vrs-standing-data/releases/download/1/routes.csv.gz",
        ] {
            let mut bad = good.clone();
            bad["assets"][0]["browser_download_url"] = json!(url);
            assert!(parse_release(&serde_json::to_vec(&bad).unwrap(), NOW).is_err());
        }
        let mut bad = good.clone();
        bad["assets"][0]["size"] = json!(MAX_ROUTES_GZIP_BYTES + 1);
        assert!(parse_release(&serde_json::to_vec(&bad).unwrap(), NOW).is_err());
        let mut bad = good;
        let duplicate = bad["assets"][0].clone();
        bad["assets"].as_array_mut().unwrap().push(duplicate);
        assert!(parse_release(&serde_json::to_vec(&bad).unwrap(), NOW).is_err());
    }

    #[test]
    fn enrichment_keeps_listed_label_observation_stamp_and_removes_expired_route() {
        let cache = installed();
        let query = query();
        let routes = cache
            .0
            .lookup_at(std::slice::from_ref(&query), NOW)
            .unwrap();
        let mut events = vec![Interrupt {
            kind: InterruptKind::Aircraft,
            event_id: query.event_id.clone(),
            valid_until_ms: 900000,
            score: 1,
            event_at_ms: 0,
            aircraft: Some(crate::aircraft_history::AircraftObservation {
                event_id: query.event_id.clone(),
                observed_at_ms: NOW,
                timezone: "America/New_York".into(),
                callsign: Some(query.callsign.clone()),
                registration: None,
                aircraft_type: None,
                source: None,
                category: None,
                latitude: query.latitude,
                longitude: query.longitude,
                distance_nm: 10.0,
                altitude_ft: None,
                altitude_datum: None,
                groundspeed_knots: None,
                track_degrees: None,
                listed_route: None,
            }),
            card: Card {
                channel_id: "aircraft".into(),
                item_id: "aircraft:abc123".into(),
                dwell_ms: 45000,
                valid_on: None,
                valid_until_ms: None,
                parts: vec![Message {
                    id: "aircraft:abc123".into(),
                    lines: vec!["CALL AAL1".into(), "OBSERVED 14:35".into()],
                    cells: vec![],
                }],
            },
        }];
        enrich_aircraft(&mut events, std::slice::from_ref(&query), &routes);
        enrich_aircraft(&mut events, std::slice::from_ref(&query), &routes);
        assert_eq!(
            events[0].card.parts[0].lines,
            vec!["CALL AAL1", "LISTED JFK → LAX", "OBSERVED 14:35"]
        );
        assert_eq!(
            events[0].aircraft.as_ref().unwrap().listed_route.as_ref(),
            routes.get("AAL1")
        );
        enrich_aircraft(&mut events, &[query], &HashMap::new());
        assert_eq!(
            events[0].card.parts[0].lines,
            vec!["CALL AAL1", "OBSERVED 14:35"]
        );
        assert!(events[0].aircraft.as_ref().unwrap().listed_route.is_none());
    }

    #[test]
    fn geometry_handles_dateline_and_validates_cached_codes() {
        assert!(distance_nm(60.0, 179.999, 60.0, -179.999) < 0.1);
        let cache = installed();
        let mut route = cache
            .0
            .lookup_at(&[query()], NOW)
            .unwrap()
            .remove("AAL1")
            .unwrap();
        route.origin_latitude = 91.0;
        assert!(!route.plausible_for(&query()));
        route.origin_latitude = 40.639801;
        route.origin = "<script>".into();
        assert!(!route.plausible_for(&query()));
    }

    #[tokio::test]
    #[ignore = "downloads the public VRS latest release and its two assets; sends no user location"]
    async fn live_vrs_release() {
        let cache = TestCache::new();
        let client = Client::builder().build().unwrap();
        let metadata = cache.0.refresh_request().run(&client).await.unwrap();
        assert!(metadata.route_count > 100_000);
        assert!(metadata.airport_count > 10_000);
        assert!(metadata.is_fresh(Utc::now().timestamp_millis()));
        println!(
            "VRS release {}: {} indexed routes, {} airports",
            metadata.release_tag, metadata.route_count, metadata.airport_count
        );
        assert_eq!(cache.0.metadata().unwrap().unwrap(), metadata);
    }
}
