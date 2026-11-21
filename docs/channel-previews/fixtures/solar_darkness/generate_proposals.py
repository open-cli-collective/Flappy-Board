#!/usr/bin/env python3
"""Author hypothetical local-calculation layouts; no astronomy engine or API runs."""
from datetime import datetime, timedelta, timezone
from pathlib import Path
from zoneinfo import ZoneInfo
import json
import math

ROOT = Path(__file__).resolve().parent.parent
ZONE = ZoneInfo('America/New_York')
START = datetime(2026, 10, 13, 16, tzinfo=timezone.utc)
OBSERVER = dict(label='Boston public test point', latitude=42.36, longitude=-71.06,
                timezone='America/New_York', elevationM=0)
CAUTION = ('Hypothetical authored design inputs and copy, not a calculated ephemeris, observation, '
           'forecast or working adapter. Only the generic board paginator processes proposalLines.')


def iso(value):
    return value.astimezone(timezone.utc).isoformat().replace('+00:00', 'Z')


def entry(index, label, schema, inputs, lines, note=''):
    now = START + timedelta(days=index)
    return dict(date=now.date().isoformat(), now=iso(now), label=label,
                provenance='synthetic proposal', note=CAUTION + ' ' + note,
                input=dict(schema=schema, hypothetical=True, observer=OBSERVER, **inputs),
                expected='unimplemented', proposalLines=lines, sourceUrls=[])


def clock(minutes):
    return f'{int(minutes) // 60:02d}:{int(minutes) % 60:02d}'


def local_at(date, minutes):
    return datetime(date.year, date.month, date.day, tzinfo=ZONE) + timedelta(minutes=minutes)


def duration(seconds):
    minutes = round(seconds / 60)
    return f'{minutes // 60}H {minutes % 60:02d}M'


def solar_cases():
    cases = []
    for index in range(30):
        now = START + timedelta(days=index)
        date = now.astimezone(ZONE).date()
        fall_back = 60 if index >= 19 else 0
        evening = local_at(date, 19 * 60 + 43 - index - fall_back)
        morning_date = date + timedelta(days=1)
        next_fall_back = 60 if index + 1 >= 19 else 0
        morning = local_at(morning_date, 5 * 60 + 15 + index * 1.2 - next_fall_back)
        elapsed = int((morning.astimezone(timezone.utc) - evening.astimezone(timezone.utc)).total_seconds())
        potential = round(3.65 - 0.035 * index, 2)
        inputs = dict(proposedModel='Local clear-sky irradiance integral; Haurwitz is a candidate, not implemented',
                      assumedClearSkyKwhPerSquareMetre=potential,
                      assumedAstronomicalNight=dict(sunAltitudeThresholdDegrees=-18,
                          eveningUtc=iso(evening), morningUtc=iso(morning), elapsedSeconds=elapsed),
                      plane='horizontal', quantity='solar energy per area, not electrical output',
                      periodLabel='TONIGHT')
        lines = ['SUN / DARK', 'CLEAR-SKY POTENTIAL', f'{potential:.2f} KWH / M²',
                 'TONIGHT: ASTRONOMICAL', f'{evening:%H:%M} - {morning:%H:%M}', duration(elapsed) + ' OF DARKNESS']
        label = 'Autumn clear-sky and darkness sketch'
        note = 'Solar energy and solar event times are invented seasonal inputs. Elapsed darkness is simple UTC interval arithmetic; the numbers do not predict sunshine, panel output or viewing quality.'
        if index == 18:
            label = 'Night spanning the clock change'
            note += ' The hypothetical interval crosses the actual November 1 clock change. Duration is measured between UTC instants, not by subtracting displayed wall-clock hours.'
        elif index == 19:
            label = 'First standard-time evening'
        elif index == 22:
            label = 'Cloudy day still has clear-sky potential'
            inputs['assumedCloudCoverPercent'] = 95
            note += ' A deliberately cloudy input does not rename or reduce the separate clear-sky potential quantity.'
        elif index == 24:
            label = 'Optional moonless interval'
            inputs['assumedMoonBelowHorizonUtc'] = [[iso(evening + timedelta(hours=3)), iso(evening + timedelta(hours=3, minutes=38))]]
            inputs['assumedMoonlessDarknessSeconds'] = 38 * 60
            lines.append('MOONLESS: 38 MIN')
            note += ' The invented 38-minute Moon-below-horizon interval is entirely inside the invented dark interval. This optional seventh row deliberately tests a second page; it is not a promise of clear skies.'
        elif index == 26:
            label = 'Rare regime: no astronomical darkness'
            inputs['assumedAstronomicalNight'] = dict(sunAltitudeThresholdDegrees=-18, regime='none', elapsedSeconds=0)
            inputs['assumedClearSkyKwhPerSquareMetre'] = 5.8
            lines = ['SUN / DARK', 'CLEAR-SKY POTENTIAL', '5.80 KWH / M²', '', 'NO ASTRONOMICAL', 'DARKNESS TONIGHT']
            note = 'Explicit rare-regime wording probe. These values intentionally are NOT an astronomical claim about Boston in November or a calculation from its latitude.'
        elif index == 27:
            label = 'Rare regime: astronomical darkness all day'
            inputs['assumedAstronomicalNight'] = dict(sunAltitudeThresholdDegrees=-18, regime='continuous', elapsedSeconds=86400)
            inputs['assumedClearSkyKwhPerSquareMetre'] = 0.0
            lines = ['SUN / DARK', 'CLEAR-SKY POTENTIAL', '0.00 KWH / M²', '', 'ASTRONOMICAL DARKNESS', 'THROUGHOUT THE DAY']
            note = 'Explicit polar-style wording probe, not a claim that Boston has continuous darkness on this date. No sunrise, sunset or night endpoint is fabricated.'
        elif index == 28:
            label = 'Tiny energy and short dark interval'
            inputs['assumedClearSkyKwhPerSquareMetre'] = 0.03
            morning = evening + timedelta(minutes=17)
            inputs['assumedAstronomicalNight'].update(morningUtc=iso(morning), elapsedSeconds=17 * 60)
            lines = ['SUN / DARK', 'CLEAR-SKY POTENTIAL', '0.03 KWH / M²', 'TONIGHT: ASTRONOMICAL',
                     f'{evening:%H:%M} - {morning:%H:%M}', '17 MIN OF DARKNESS']
            note = 'Deliberately wild but internally matched numerical/interval fixture; not a physically predicted Boston season. Checks small nonzero quantities without rounding them to zero.'
        elif index == 29:
            label = 'Darkness with Moon timing unavailable'
            inputs['assumedMoonBelowHorizonUtc'] = None
            note += ' Missing Moon timing leaves astronomical darkness intact and omits a moonless-duration claim.'
        cases.append(entry(index, label, 'proposed.local.solar_darkness.v1', inputs, lines, note))
    return cases


def motion_cases():
    cases = []
    stars = ['VEGA', 'DENEB', 'ALTAIR', 'SIRIUS', 'BETELGEUSE', 'ALDEBARAN',
             'RIGIL KENTAURUS', 'FOMALHAUT', 'POLLUX', 'CAPELLA', 'ARCTURUS',
             'ALPHA CENTAURI', 'ANTARES', 'REGULUS', 'SPICA']
    for index in range(30):
        now = START + timedelta(days=index)
        midnight = now.astimezone(ZONE).replace(hour=0, minute=0, second=0, microsecond=0)
        elapsed = int((now - midnight.astimezone(timezone.utc)).total_seconds())
        if index < 15 or index == 19:
            orbit_speed = round(29.8 + index * 0.01, 2)
            spin_speed = 0.4651 * math.cos(math.radians(OBSERVER['latitude']))
            orbit_km, spin_km = orbit_speed * elapsed, spin_speed * elapsed
            orbit_mi = round(orbit_km / 1.609344 / 1000) * 1000
            spin_mi = round(spin_km / 1.609344 / 100) * 100
            inputs = dict(anchorUtc=iso(midnight), elapsedSeconds=elapsed,
                          assumedOrbitalSpeedKmPerSecond=orbit_speed,
                          assumedEquatorialRotationSpeedKmPerSecond=0.4651,
                          derivedIllustrativeOrbitalPathKm=orbit_km,
                          derivedIllustrativeLatitudeRotationArcKm=spin_km,
                          combineDistances=False)
            lines = ['YOU ARE MOVING', 'SINCE MIDNIGHT', 'EARTH AROUND THE SUN',
                     f'~{orbit_mi:,} MI', 'YOUR ROTATION ARC', f'~{spin_mi:,} MI']
            label = 'Two separate paths since midnight'
            note = 'Distances are illustrative arithmetic from explicit assumed speeds, not orbital-model results. Earth’s solar path and the latitude’s rotation arc remain separate and must never be added into an absolute distance through space.'
            if index == 19:
                label = 'Midnight anchor across the clock change'
                note += ' On this actual civil-clock transition day, elapsed UTC time since local midnight differs from the displayed clock hour; the two path quantities use elapsed seconds.'
            cases.append(entry(index, label, 'proposed.local.motion_paths.v1', inputs, lines, note))
        else:
            star = stars[index - 15]
            minute = (18 * 60 + 37 - (index - 15) * 47) % (24 * 60)
            daytime = minute < 18 * 60
            below = star in ['RIGIL KENTAURUS', 'ALPHA CENTAURI']
            transit = local_at(now.astimezone(ZONE).date(), minute)
            inputs = dict(proposedCatalog='Bundled bright-star catalog; not implemented',
                          starName=star, assumedMeridianCrossingUtc=iso(transit),
                          assumedDaytime=daytime, assumedAboveHorizon=not below,
                          visibilityClaim=False)
            lines = ['THE CELESTIAL CLOCK', star, 'CROSSES YOUR MERIDIAN', f'AT {clock(minute)}',
                     'BELOW THE HORIZON' if below else ('DAYTIME GEOMETRY' if daytime else 'A GEOMETRIC CROSSING')]
            label = f'{star.title()} meridian-crossing copy'
            note = 'The named star is real, but this crossing time and state are authored hypothetical values. No catalog position or astronomy engine was used. Daytime/below-horizon labels prevent a viewing invitation; a meridian crossing does not promise visibility.'
            if index == 25:
                label = 'Optional lunar-motion extension'
                inputs = dict(proposedExtension='Moon motion, outside the baseline two-path concept',
                              anchorUtc=iso(midnight), elapsedSeconds=elapsed,
                              assumedLunarOrbitalSpeedKmPerSecond=1.02,
                              derivedIllustrativeLunarPathKm=1.02 * elapsed)
                miles = round(1.02 * elapsed / 1.609344 / 1000) * 1000
                lines = ['THE MOON IN MOTION', 'AROUND THE EARTH', 'ABOUT 1 KM / SECOND',
                         '', 'SINCE MIDNIGHT', f'~{miles:,} MI ALONG ORBIT']
                note = 'Optional authored extension beyond the baseline spec. Approximate distance comes only from the explicit hypothetical 1.02 km/s input and elapsed time; it is not a computed lunar ephemeris or a new implemented feature.'
            cases.append(entry(index, label, 'proposed.local.celestial_clock.v1', inputs, lines, note))
    return cases


def main():
    for channel, cases in [('solar_darkness', solar_cases()), ('motion_celestial', motion_cases())]:
        assert len(cases) == 30
        for index, case in enumerate(cases):
            assert case['date'] == (START + timedelta(days=index)).date().isoformat()
            assert case['expected'] == 'unimplemented' and case['input']['hypothetical']
            assert case['proposalLines'] and case['provenance'] == 'synthetic proposal'
            json.dumps(case, allow_nan=False)
        output = ROOT / channel
        output.mkdir(parents=True, exist_ok=True)
        (output / 'cases.json').write_text(json.dumps(cases, indent=2, ensure_ascii=False) + '\n')
        (output / 'NOTES.md').write_text(
            '# ' + channel.replace('_', ' ').title() + ' proposal fixtures\n\n' + CAUTION + '\n\n'
            'All 30 cases intentionally return `unimplemented`. Their inputs use proposed local-calculation schemas, never a purported provider response. Seasonal values, extreme regimes and star event times are authored assumptions. Simple interval/path arithmetic only checks internal consistency; it is not an astronomy engine. Cases explicitly flag rare scenarios that do not describe Boston on their printed dates.\n\n'
            'The six-row target is deliberately sparse; the optional moonless row tests a second page. Clear-sky energy is energy per horizontal area, not electricity output. Astronomical darkness uses a proposed −18° threshold. Path distances remain separate. No geometric star crossing promises visibility.\n\n'
            'Regenerate both new sets offline with `rtk proxy python3 docs/channel-previews/fixtures/solar_darkness/generate_proposals.py`. No live configuration, content or data changes.\n')
        print(channel, len(cases), 'unimplemented proposals')


if __name__ == '__main__':
    main()
