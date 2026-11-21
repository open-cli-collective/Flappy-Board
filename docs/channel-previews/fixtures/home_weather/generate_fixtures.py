#!/usr/bin/env python3
"""Deterministic provider-input previews. Never reads the app's config or database."""
from copy import deepcopy
from datetime import datetime, timedelta, timezone
from pathlib import Path
import hashlib
import json

ROOT = Path(__file__).resolve().parent.parent
START = datetime(2026, 10, 13, 16, tzinfo=timezone.utc)
BOSTON = dict(postal_code='02108', latitude=42.36, longitude=-71.06,
              timezone='America/New_York', elevation=0.0)


def iso(value):
    return value.isoformat().replace('+00:00', 'Z')


def milliseconds(value):
    return int(value.timestamp() * 1000)


def save(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + '\n')


def case(index, label, payload, expected='card', note='', provenance='synthetic'):
    now = START + timedelta(days=index)
    return dict(date=now.date().isoformat(), now=iso(now), label=label,
                provenance=provenance, note=note, input=payload, expected=expected)


def weather(now, code=2, temperature=15.2, wind=12.3, direction=270, hourly_codes=None):
    return {
        'latitude': 42.36, 'longitude': -71.06, 'timezone': 'GMT',
        'timezone_abbreviation': 'GMT', 'utc_offset_seconds': 0, 'elevation': 0.0,
        'current_units': {'time': 'unixtime', 'temperature_2m': '°C',
                          'apparent_temperature': '°C', 'weather_code': 'wmo code',
                          'is_day': '', 'wind_speed_10m': 'mp/h', 'wind_direction_10m': '°'},
        'current': {'time': int(now.timestamp()), 'temperature_2m': temperature,
                    'apparent_temperature': round(temperature - 2.4, 1),
                    'weather_code': code, 'is_day': 1,
                    'wind_speed_10m': wind, 'wind_direction_10m': direction},
        'hourly_units': {'time': 'unixtime', 'temperature_2m': '°C',
                         'weather_code': 'wmo code', 'is_day': ''},
        'hourly': {'time': [int((now + timedelta(hours=i)).timestamp()) for i in range(1, 4)],
                   'temperature_2m': [round(temperature + delta, 1) for delta in (0.8, -0.5, -1.2)],
                   'weather_code': hourly_codes or [code, code, code], 'is_day': [1, 1, 1]},
    }


def weather_cases():
    original = json.loads((ROOT / 'home_weather/open-meteo-boston-original.json').read_text())
    cases = [case(0, 'Public Boston model capture', original,
                  provenance='real capture replay',
                  note='Unmodified public Boston Open-Meteo response captured 2026-10-13 at 11:04 UTC; replayed at 16:00 UTC the same day. Regional model data, not a home sensor. Source URL and original response are adjacent. This is not a 30-day forecast.')]
    codes = [0, 1, 2, 3, 45, 48, 51, 53, 55, 56, 57, 61, 63, 65, 66, 67,
             71, 73, 75, 77, 80, 81, 82, 85, 86, 95, 96, 99]
    labels = ['Clear and calm', 'Mostly clear after dark', 'Cloud cover changes', 'Low autumn fog',
              'Rime fog and icy drizzle', 'Light drizzle to steady rain', 'Freezing drizzle labels',
              'Dense freezing drizzle', 'Heavy rain shower wrapping', 'Freezing rain labels',
              'First snow and snow grains', 'Snow showers at dusk', 'Thunderstorm and hail labels',
              'A mild breezy afternoon', 'Single digit Celsius', 'Crossing freezing',
              'Very windy cold front', 'Missing feels-like and wind direction']
    condition_sets = [
        (0, [0, 1, 2]), (1, [0, 1, 2]), (3, [2, 3, 1]), (45, [45, 3, 2]),
        (48, [56, 57, 67]), (51, [53, 55, 61]), (56, [56, 57, 66]),
        (57, [57, 67, 99]), (82, [80, 81, 82]), (67, [56, 66, 67]),
        (71, [73, 75, 77]), (85, [85, 86, 75]), (99, [95, 96, 99]),
        (1, [0, 1, 2]), (3, [3, 3, 2]), (66, [66, 71, 77]),
        (3, [2, 63, 65]), (2, [2, 3, 3]),
    ]
    for index, label in enumerate(labels, 1):
        now = START + timedelta(days=index)
        code, hourly_codes = condition_sets[index - 1]
        temperature = {5: -3.2, 7: -1.5, 8: -0.8, 10: -1.1, 11: -2.0, 12: -3.5}.get(
            index, round(19.4 - index * 0.85, 1))
        payload = weather(now, code,
                          temperature=temperature,
                          wind=round((index * 4.6) % 38, 1), direction=(index * 45) % 360,
                          hourly_codes=hourly_codes)
        note = 'Synthetic seasonal display fixture using documented Open-Meteo WMO weather codes and units; not a forecast.'
        if index == 2:
            payload['current'].update(weather_code=1, is_day=0)
            payload['hourly'].update(weather_code=[0, 1, 2], is_day=[0, 0, 0])
            note += ' Night flags deliberately exercise all three night labels despite the fixed midday preview clock.'
        if index == 5:
            payload['current']['weather_code'] = 48
            payload['hourly']['weather_code'] = [56, 57, 67]
        if index == 7:
            payload['current']['weather_code'] = 56
            payload['hourly']['weather_code'] = [56, 57, 66]
        if index == 8:
            payload['current']['weather_code'] = 57
            payload['hourly']['weather_code'] = [57, 67, 99]
        if index == 9:
            payload['current']['weather_code'] = 82
            payload['hourly']['weather_code'] = [80, 81, 82]
        if index == 10:
            payload['current']['weather_code'] = 67
            payload['hourly']['weather_code'] = [56, 66, 67]
        if index == 12:
            payload['hourly'].update(weather_code=[85, 86, 75], is_day=[1, 0, 0])
        if index == 13:
            payload['current']['weather_code'] = 99
            payload['hourly']['weather_code'] = [95, 96, 99]
        if index == 16:
            payload['current'].update(temperature_2m=-0.1, apparent_temperature=-4.0)
            payload['hourly']['temperature_2m'] = [0.1, -0.1, -1.1]
        if index == 17:
            payload['current'].update(wind_speed_10m=67.6, wind_direction_10m=359.8)
        if index == 18:
            payload['current'].update(apparent_temperature=None, wind_direction_10m=None)
            note += ' Missing optional measurements stay absent, never zero-filled.'
        cases.append(case(index, label, payload, note=note))
    now = START + timedelta(days=19)
    payload = weather(now, 99, -80.0, 320.0, 315, [57, 67, 99])
    payload['current']['apparent_temperature'] = -110.0
    cases.append(case(19, 'Wild cold and storm text stress', payload,
                      note='Deliberately unrealistic Boston scenario: schema-valid -80 C, -110 C feels-like and 320 mph wind. Exercises long signed temperatures and longest condition labels; not meteorological advice or a forecast. November 1 uses EST after the daylight-saving transition.'))
    payload = weather(START + timedelta(days=20), 67, -150.0, 400.0, 360, [57, 96, 99])
    payload['current']['apparent_temperature'] = 100.0
    payload['hourly']['temperature_2m'] = [-150.0, 100.0, -0.1]
    cases.append(case(20, 'Parser-limit numerical stress', payload,
                      note='Deliberately impossible combination at accepted numeric boundaries: -150 C to +100 C and 400 mph. Tests readable wrapping, units and finite values only.'))
    payload = weather(START + timedelta(days=21), 3, 6.0)
    payload['current'] = None
    payload['hourly'].update(temperature_2m=[None, 5.5, None], weather_code=[57, None, 99])
    cases.append(case(21, 'Forecast only with partial measurements', payload,
                      note='Current observation absent; three future periods retain whichever temperature or condition exists. Null values are not fabricated as zero.'))
    now = START + timedelta(days=22)
    payload = weather(now, 1, 8.0, hourly_codes=[57, 67, 99])
    payload['current']['time'] = int((now - timedelta(hours=7)).timestamp())
    payload['hourly']['temperature_2m'] = [-1.0, -1.5, 2.0]
    cases.append(case(22, 'Stale current but usable future forecast', payload,
                      note='Current observation is seven hours old and must disappear. Genuine future fixture intervals remain eligible.'))
    payload = weather(START + timedelta(days=23), 65535, 7.0, hourly_codes=[65535, 97, 99])
    cases.append(case(23, 'Unknown code and compatibility fallback', payload,
                      note='Synthetic schema-valid compatibility probe. 65535 is not an official WMO weather code and must use CONDITIONS VARY; 97 exercises the existing HEAVY THUNDERSTORM compatibility label outside Open-Meteo’s documented code list.'))
    now = START + timedelta(days=24)
    payload = weather(now)
    payload['current']['time'] = int((now - timedelta(hours=7)).timestamp())
    payload['hourly']['time'] = [int((now - timedelta(hours=i)).timestamp()) for i in [3, 2, 1]]
    cases.append(case(24, 'Everything is stale or already past', payload, 'empty',
                      note='Parsing succeeds, but the seven-hour-old current reading and past forecast periods cannot produce a card.'))
    payload = weather(START + timedelta(days=25)); payload.pop('hourly'); payload['current']['time'] = None
    cases.append(case(25, 'Observation has no time', payload, 'error', note='No timestamped observation and no forecast: parser must reject the unusable response.'))
    payload = weather(START + timedelta(days=26)); payload['current_units']['temperature_2m'] = '°F'
    cases.append(case(26, 'Unexpected Fahrenheit source units', payload, 'error', note='The adapter requested Celsius; source unit mismatch must fail rather than double-convert a number.'))
    payload = weather(START + timedelta(days=27)); payload['hourly']['temperature_2m'] = [9.0]
    cases.append(case(27, 'Misaligned hourly arrays', payload, 'error', note='Three times paired with only one nonempty temperature array entry: reject the complete response.'))
    now = START + timedelta(days=28)
    payload = weather(now); payload['current'] = None
    payload['hourly']['time'] = [int((now - timedelta(hours=i)).timestamp()) for i in [3, 2, 1]]
    cases.append(case(28, 'Past-only forecast', payload, 'empty', note='Valid raw periods all precede now; no future forecast card is invented.'))
    payload = weather(START + timedelta(days=29)); payload.pop('hourly')
    for field in payload['current']:
        if field != 'time': payload['current'][field] = None
    cases.append(case(29, 'Timed observation with all measurements null', payload, 'empty', note='A valid observation time does not turn missing measurements into content.'))
    archive = json.loads((ROOT / 'home_weather/open-meteo-boston-archive-original.json').read_text())
    hours = archive['hourly']
    windows = [(index, code) for index, code in enumerate(hours['weather_code'][:-3])
               if code in [65, 0]
               and all(value is not None for value in hours['temperature_2m'][index:index + 4])]
    rain = next(index for index, code in windows if code == 65)
    clear = next(index for index, code in windows if code == 0 and index > rain)
    for index, source_index, label in [(14, rain, 'Retrospective Boston heavy rain'),
                                       (15, clear, 'Retrospective Boston clearing sky')]:
        now = START + timedelta(days=index)
        original_at = datetime.fromtimestamp(hours['time'][source_index], timezone.utc)
        payload = weather(now, hours['weather_code'][source_index],
                          hours['temperature_2m'][source_index])
        payload['current'].update(apparent_temperature=None, wind_speed_10m=None,
                                  wind_direction_10m=None, is_day=None)
        payload['hourly'].update(temperature_2m=hours['temperature_2m'][source_index + 1:source_index + 4],
                                 weather_code=hours['weather_code'][source_index + 1:source_index + 4],
                                 is_day=[None, None, None])
        cases[index] = case(index, label, payload, provenance='historical-replay; retrospective model values with shifted timestamps',
                            note=f'Actual public Boston Open-Meteo archive values beginning {iso(original_at)}. That hour and its next three recorded model hours are adapted into the existing current/hourly input shape with timestamps shifted to this preview date. The displayed future-looking rows are retrospective values, NOT a historical forecast or a prediction for this date. Wind, feels-like and day/night were not requested and remain null. Full 720-hour archive and retrieval evidence are adjacent.')
    represented_codes = set()
    for item in cases:
        current = item['input'].get('current') or {}
        represented_codes.add(current.get('weather_code'))
        represented_codes.update((item['input'].get('hourly') or {}).get('weather_code', []))
    assert set(codes) <= represented_codes, set(codes) - represented_codes
    return cases


def alert(now, event, key='primary', sent_hours=2, **changes):
    properties = dict(id=f'urn:preview:nws:{now.date()}:{key}', event=event, severity='Moderate',
                      status='Actual', scope='Public', messageType='Alert',
                      sent=iso(now - timedelta(hours=sent_hours)),
                      effective=iso(now - timedelta(hours=sent_hours)),
                      onset=iso(now - timedelta(hours=1)), expires=iso(now + timedelta(hours=8)),
                      ends=iso(now + timedelta(hours=10)), references=[],
                      areaDesc='Suffolk County; Eastern Norfolk County',
                      headline=f'{event} for Boston and surrounding communities',
                      description='Source-shaped synthetic fixture text; this field must never appear on the board.',
                      instruction=None, sender='w-nws.webmaster@noaa.gov', senderName='NWS Boston/Norton MA',
                      category='Met', certainty='Likely', urgency='Expected', response='None')
    properties.update(changes)
    return dict(type='Feature', geometry=None, properties=properties)


def alert_collection(features):
    return dict(type='FeatureCollection', features=features)


def alert_reference(feature):
    p = feature['properties']
    return dict(identifier=p['id'], sent=p['sent'], sender=p['sender'])


def alert_cases():
    source = json.loads((ROOT / 'nws_alerts/nws-public-point-original.json').read_text())
    cases = [case(0, 'Real public Flood Warning replay', source, provenance='real public alert replay',
                  note='Unmodified official NWS point response captured 2026-10-13 for public polygon-derived point 33.88495,-80.98656 in South Carolina. Rendered in the fixed Boston display timezone solely to inspect typography. This was NOT a Boston alert. Original timestamps retained; source evidence is adjacent.')]
    events = ['Wind Advisory', 'Flood Watch', 'Severe Thunderstorm Warning', 'Tornado Watch',
              'Tornado Warning', 'Flash Flood Watch', 'Flash Flood Warning', 'Winter Storm Watch',
              'Winter Storm Warning', 'Winter Weather Advisory', 'Freezing Fog Advisory',
              'Heavy Freezing Spray Warning', 'Hurricane Force Wind Watch', 'Extreme Wind Warning',
              'Dense Smoke Advisory', 'Lake Effect Snow Warning', 'Blizzard Warning', 'Air Quality Alert']
    for index, event in enumerate(events, 1):
        now = START + timedelta(days=index)
        item = alert(now, event)
        if index in (2, 4, 8, 13):
            item['properties']['onset'] = iso(now + timedelta(hours=12))
            item['properties']['ends'] = iso(now + timedelta(hours=24))
        if index == 3:
            item['properties'].update(expires=iso(now + timedelta(minutes=30)), ends=iso(now + timedelta(minutes=20)))
        if index == 10:
            item['properties']['ends'] = None
        if index == 14:
            item['properties'].update(severity='Extreme', urgency='Immediate')
        cases.append(case(index, event, alert_collection([item]),
                          note='Synthetic fixture using an official NWS event name; not an issued alert or a forecast. Event type and local validity time only; area, headline, description and urgency must not leak onto the board.'))
    now = START + timedelta(days=19)
    old = alert(now, 'Flood Watch', 'old', sent_hours=3)
    updated = alert(now, 'Flood Watch', 'update', sent_hours=1,
                    messageType='Update', references=[alert_reference(old)],
                    expires=iso(now + timedelta(hours=4)))
    cases.append(case(19, 'Update replaces the earlier watch', alert_collection([old, updated]),
                      note='Synthetic CAP reference chain: show only the update. The November 1 validity uses EST after the clock change.'))
    now = START + timedelta(days=20)
    old = alert(now, 'Flood Warning', 'old')
    cancelled = alert(now, 'Flood Warning', 'cancel', sent_hours=1,
                      messageType='Cancel', references=[alert_reference(old)])
    survivor = alert(now, 'Heat Advisory', 'survivor')
    cases.append(case(20, 'Cancel one message, preserve another', alert_collection([old, cancelled, survivor]),
                      note='Synthetic out-of-season heat advisory remains while the referenced flood warning is canceled. Only the heat advisory should render.'))
    now = START + timedelta(days=21)
    cases.append(case(21, 'Watch, warning and advisory coexist', alert_collection([
        alert(now, 'Hurricane Force Wind Watch', 'watch', sent_hours=3),
        alert(now, 'Heavy Freezing Spray Warning', 'warning', sent_hours=2),
        alert(now, 'Winter Weather Advisory', 'advisory', sent_hours=1)]),
        note='Deliberately wild, synthetic three-message combination. Preserve WATCH/WARNING/ADVISORY and produce three ordinary rotation candidates without urgency priority.'))
    now = START + timedelta(days=22)
    cases.append(case(22, 'Warning begins later than information expiry', alert_collection([
        alert(now, 'Hurricane Force Wind Warning', onset=iso(now + timedelta(hours=12)),
              expires=iso(now + timedelta(hours=4)), ends=iso(now + timedelta(days=2)))]),
        note='Synthetic future-onset event. Active CAP information still renders; UNTIL uses the information expiry, not the event end two days later.'))
    now = START + timedelta(days=23)
    cases.append(case(23, 'Long event name and midnight validity', alert_collection([
        alert(now, 'Heavy Freezing Spray Warning', expires=iso(now + timedelta(hours=13)), ends=None)]),
        note='Synthetic official long event name. Expiry crosses midnight in Boston and should retain its new calendar date.'))
    cases.append(case(24, 'No active NWS messages', alert_collection([]), 'empty', note='A successful empty response means the channel is skipped.'))
    now = START + timedelta(days=25)
    cases.append(case(25, 'Test and exercise suppression', alert_collection([
        alert(now, 'Tornado Warning', 'test', status='Test'),
        alert(now, 'Winter Storm Warning', 'exercise', status='Exercise')]), 'empty',
        note='Official-style test/exercise envelopes must never become board warnings.'))
    now = START + timedelta(days=26)
    cases.append(case(26, 'Expiry exactly at now', alert_collection([
        alert(now, 'Wind Advisory', expires=iso(now), ends=iso(now + timedelta(hours=1)))]), 'empty',
        note='Expiry is exclusive: an alert expiring exactly now is already ineligible.'))
    now = START + timedelta(days=27)
    old = alert(now, 'Flood Warning', 'old')
    cancelled = alert(now, 'Flood Warning', 'cancel', sent_hours=1,
                      messageType='Cancel', references=[alert_reference(old)])
    cases.append(case(27, 'All messages canceled', alert_collection([old, cancelled]), 'empty',
                      note='The cancellation removes its predecessor; cancellation text itself is not a card.'))
    now = START + timedelta(days=28)
    cases.append(case(28, 'Malformed expiry timestamp', alert_collection([
        alert(now, 'Winter Storm Warning', expires='not-a-timestamp')]), 'error',
        note='Malformed required validity field causes parser failure rather than claiming there are no alerts.'))
    payload = alert_collection([]); payload['pagination'] = {'next': 'https://api.weather.gov/alerts?cursor=preview'}
    cases.append(case(29, 'Incomplete paginated response', payload, 'error',
                      note='A response with a next page is incomplete; it must not silently replace the full local snapshot.'))
    return cases


def quake(now, key, mag, place, latitude, longitude, depth=10.0, hours_ago=2):
    return dict(type='Feature', id=f'preview-{now.date()}-{key}',
                properties=dict(type='earthquake', mag=mag, place=place,
                                time=milliseconds(now - timedelta(hours=hours_ago)),
                                updated=milliseconds(now - timedelta(minutes=5)),
                                status='reviewed', magType='mw', tsunami=0, felt=None),
                geometry=dict(type='Point', coordinates=[longitude, latitude, depth]))


def quake_feed(now, features):
    return dict(type='FeatureCollection', metadata=dict(generated=milliseconds(now), status=200,
                title='USGS All Earthquakes, Past Week', api='1.14.1', count=len(features)), features=features)


def shifted_real_quake(source, now, feature):
    delta = milliseconds(now) - source['metadata']['generated']
    shifted = deepcopy(feature)
    for key in ['time', 'updated']:
        if isinstance(shifted['properties'].get(key), int): shifted['properties'][key] += delta
    return quake_feed(now, [shifted])


def quake_cases():
    source = json.loads((ROOT / 'earthquakes/usgs-fdsn-sep13-oct12-original.json').read_text())
    eligible = [feature for feature in source['features']
                if feature['properties'].get('type') == 'earthquake'
                and isinstance(feature['properties'].get('mag'), (float, int))
                and feature['properties']['mag'] >= 6.0]
    assert eligible, 'Real capture must contain a globally eligible earthquake'
    eligible.sort(key=lambda feature: feature['properties']['time'], reverse=True)
    chosen = eligible[:2] if len(eligible) >= 2 else eligible * 2
    preserved = deepcopy(source); preserved['features'] = chosen
    preserved['metadata']['count'] = len(chosen)
    save(ROOT / 'earthquakes/usgs-selected-original.json', preserved)
    cases = []
    for index, feature in enumerate(chosen):
        now = START + timedelta(days=index)
        original_at = datetime.fromtimestamp(feature['properties']['time'] / 1000, timezone.utc)
        cases.append(case(index, f"Historical public M{feature['properties']['mag']:.1f} replay", shifted_real_quake(source, now, feature),
                          provenance='historical-replay; timestamps shifted',
                          note=f"Actual USGS event {feature['id']} originally at {iso(original_at)}. Magnitude, place and coordinates are unchanged; event/updated/feed timestamps are shifted together to preserve source age at the preview clock. Not a new earthquake prediction. Original subset and source evidence are adjacent."))
    scenarios = [
        ('Local minimum magnitude', 2.0, '3 km NE of Boston, Massachusetts', 42.38, -71.04, 4.2, 1),
        ('Local offshore tremor', 3.1, '24 km E of Gloucester, Massachusetts', 42.61, -70.39, 12.7, 4),
        ('Nearby New Hampshire', 2.8, '7 km NNW of Concord, New Hampshire', 43.27, -71.57, 6.8, 20),
        ('Regional New York', 4.5, '12 km WNW of Plattsburgh, New York', 44.74, -73.60, 15.4, 6),
        ('Regional Quebec', 5.1, '18 km ENE of Quebec City, Canada', 46.87, -71.00, 22.0, 40),
        ('Worldwide Pacific', 6.0, '52 km E of Kimbe, Papua New Guinea', -5.55, 150.61, 72.6, 3),
        ('Long offshore place', 6.4, '156 km SSE of Neiafu, Tonga', -19.99, -173.38, 35.2, 55),
        ('Missing depth', 4.7, '9 km S of Ottawa, Canada', 45.34, -75.70, None, 9),
        ('Negative reported depth', 2.4, '2 km E of Portsmouth, New Hampshire', 43.08, -70.73, -1.5, 2),
        ('Deep global event', 6.6, 'Fiji region', -20.55, -178.74, 643.8, 8),
        ('Small distance wording', 2.1, 'Boston, Massachusetts', 42.36, -71.06, 3.4, 1),
        ('South Sandwich long label', 7.2, 'South Sandwich Islands region', -57.54, -25.73, 34.6, 76),
        ('Regional Appalachian event', 4.8, '14 km WSW of Roanoke, Virginia', 37.20, -80.06, 11.1, 22),
        ('Previous local day', 2.6, '6 km E of Worcester, Massachusetts', 42.27, -71.73, 8.5, 18),
        ('Near seven-day boundary', 6.1, 'Vanuatu region', -16.35, 167.87, 120.0, 167.983333),
        ('Very long but valid place', 8.9, '188 km east-southeast of the remote northern coast of the South Sandwich Islands, southern Atlantic Ocean', -56.94, -24.15, 16.3, 26),
        ('Magnitude upper boundary', 10.0, 'South of the Fiji Islands', -25.81, 179.04, 999.9, 3),
        ('Shallow local plus long precision', 3.299, '5 km W of Haverhill, Massachusetts', 42.78, -71.14, 0.04, 7),
        ('Unicode source place', 6.2, '19 km WSW of San José, Costa Rica', 9.88, -84.24, 19.8, 13),
        ('Distant Alaska event', 6.7, '112 km SSE of Sand Point, Alaska', 54.42, -159.67, 47.3, 30),
        ('Non-event records mixed with real shape', 2.7, '4 km N of Lowell, Massachusetts', 42.68, -71.31, 5.0, 2),
        ('Multiple eligible regions', 4.6, '11 km SE of Montreal, Canada', 45.43, -73.46, 17.2, 1),
    ]
    for index, (label, mag, place, lat, lon, depth, age) in enumerate(scenarios, 2):
        now = START + timedelta(days=index)
        primary = quake(now, 'primary', mag, place, lat, lon, depth, age)
        features = [primary]
        note = 'Synthetic USGS-shaped event for fixed Boston distance, local-calendar age and typography checks; not an actual event or prediction.'
        if index in (17, 18):
            note += ' Deliberately extreme magnitude/place/depth scenario stays within parser bounds and stresses multi-part wrapping.'
        if index == 9:
            note += ' Null depth is deliberately omitted from the card, without dropping the earthquake.'
        if index == 16:
            note += ' Event is one minute inside the seven-day limit and should receive the correspondingly short expiry.'
        if index == 22:
            blast = quake(now, 'blast', 4.0, 'Quarry near Concord, New Hampshire', 43.20, -71.50)
            blast['properties']['type'] = 'quarry blast'
            bad = deepcopy(primary); bad['id'] += '-bad'; bad['properties']['mag'] = None
            features.extend([blast, bad])
            note += ' Quarry blast and null-magnitude records must be ignored while the primary earthquake remains.'
        if index == 23:
            features.extend([quake(now, 'local', 2.2, '3 km NE of Boston, Massachusetts', 42.38, -71.04, 4.0, 3),
                             quake(now, 'global', 6.3, 'Kermadec Islands region', -29.10, -177.40, 34.0, 5)])
            note += ' Three candidates should remain, sorted by recency rather than severity.'
        cases.append(case(index, label, quake_feed(now, features), note=note))
    now = START + timedelta(days=24)
    cases.append(case(24, 'Empty successful USGS collection', quake_feed(now, []), 'empty', note='Fresh successful feed with no records skips the channel.'))
    now = START + timedelta(days=25)
    cases.append(case(25, 'Far-away event below global threshold', quake_feed(now, [quake(now, 'far', 5.9, 'Fiji region', -20.5, -178.7)]), 'empty',
                      note='The event parses but is over 1500 km from Boston and below worldwide M6.0 eligibility.'))
    now = START + timedelta(days=26)
    cases.append(case(26, 'Exactly seven days old', quake_feed(now, [quake(now, 'old', 7.1, 'Vanuatu region', -16.3, 167.8, hours_ago=168)]), 'empty',
                      note='The seven-day lower bound is exclusive; no stale event is carried forward.'))
    now = START + timedelta(days=27)
    broken = quake(now, 'broken', 4.5, 'Boston, Massachusetts', 42.36, -71.06)
    broken['geometry']['coordinates'] = [-71.06, 42.36]
    cases.append(case(27, 'Malformed individual geometry', quake_feed(now, [broken]), 'empty',
                      note='A two-coordinate point lacks the required third depth slot; the record is ignored. Null in a three-coordinate point remains allowed.'))
    now = START + timedelta(days=28)
    stale = quake_feed(now, [quake(now, 'stale', 6.5, 'Fiji region', -20.5, -178.7)])
    stale['metadata']['generated'] = milliseconds(now - timedelta(hours=1))
    cases.append(case(28, 'Feed generation exactly one hour old', stale, 'error', note='The provider envelope is stale at the one-hour boundary and must fail before content selection.'))
    now = START + timedelta(days=29)
    failure = quake_feed(now, []); failure['metadata']['status'] = 503
    cases.append(case(29, 'Upstream service-error envelope', failure, 'error', note='A non-success metadata status is an error, not an empty earthquake day.'))
    return cases


def validate(cases, channel):
    assert len(cases) == 30, (channel, len(cases))
    assert sum(item['expected'] == 'card' for item in cases) >= 24
    for index, item in enumerate(cases):
        assert item['date'] == (START + timedelta(days=index)).date().isoformat()
        assert item['now'] == iso(START + timedelta(days=index))
        assert set(item) == {'date', 'now', 'label', 'provenance', 'note', 'input', 'expected'}
        assert isinstance(item['input'], dict) and item['label'] and item['note'] and item['provenance']
        assert item['expected'] in {'card', 'empty', 'error'}
        json.dumps(item, allow_nan=False)
    print(channel, {kind: sum(item['expected'] == kind for item in cases) for kind in ['card', 'empty', 'error']})


def main():
    channels = {'home_weather': weather_cases(), 'nws_alerts': alert_cases(), 'earthquakes': quake_cases()}
    for channel, cases in channels.items():
        validate(cases, channel)
        save(ROOT / channel / 'cases.json', cases)
    nws_evidence = json.loads((ROOT / 'nws_alerts/source-evidence.json').read_text())
    nws_evidence.update(preview_location=BOSTON, replay_caveat='South Carolina source reused only for formatting; not a Boston warning.',
                        documentation='https://www.weather.gov/documentation/services-web-alerts')
    save(ROOT / 'nws_alerts/source-evidence.json', nws_evidence)
    original = ROOT / 'earthquakes/usgs-fdsn-sep13-oct12-original.json'
    source = json.loads(original.read_text())
    historical_evidence = json.loads((ROOT / 'earthquakes/historical-evidence.json').read_text())
    save(ROOT / 'earthquakes/source-evidence.json', dict(
        source=historical_evidence['source'],
        original_generated_ms=source['metadata']['generated'], original_feature_count=len(source['features']),
        original_sha256=hashlib.sha256(original.read_bytes()).hexdigest(),
        preserved_subset='usgs-selected-original.json', preview_location=BOSTON,
        replay_caveat='Only timestamps are shifted together; magnitude, place and geometry remain original. Synthetic cases are separately labeled.',
        documentation='https://earthquake.usgs.gov/earthquakes/feed/v1.0/geojson.php'))


if __name__ == '__main__':
    main()
