#!/usr/bin/env python3
"""Generate synthetic preview dossiers only; never imports or changes production code."""
import copy
import json
import math
from datetime import date, datetime, time, timedelta, timezone
from pathlib import Path
from zoneinfo import ZoneInfo

ROOT = Path(__file__).resolve().parent.parent
START = date(2026, 10, 13)
BOSTON = {"postal_code": "02108", "latitude": 42.36, "longitude": -71.06,
          "elevation": 0.0, "timezone": "America/New_York"}
PROPOSAL = "Synthetic design proposal; no production adapter or verified prediction"
AIR_SOURCE = ["https://www.adsb.lol/docs/open-data/api/",
              "https://github.com/wiedehopf/readsb/blob/dev/README-json.md"]
SUN_SOURCE = ["https://rhodesmill.org/skyfield/almanac.html",
              "https://gml.noaa.gov/grad/solcalc/calcdetails.html"]


def clock(i):
    return datetime.combine(START + timedelta(days=i), time(16), timezone.utc)


def iso(value):
    return value.isoformat(timespec="seconds").replace("+00:00", "Z")


def entry(i, label, payload, lines=None, note="", urls=(), expected="unimplemented"):
    result = {"date": str(START + timedelta(days=i)), "now": iso(clock(i)),
              "label": label, "provenance": PROPOSAL, "note": note,
              "input": payload, "expected": expected, "sourceUrls": list(urls)}
    if lines is not None:
        result["proposalLines"] = lines
    return result


def write(channel, cases, notes):
    assert len(cases) == 30, (channel, len(cases))
    assert len({case["label"] for case in cases}) == 30, channel
    for i, case in enumerate(cases):
        assert case["date"] == str(START + timedelta(days=i))
        assert case["now"] == iso(clock(i))
        assert case["expected"] in {"card", "empty", "error", "unimplemented"}
        if channel != "aircraft":
            assert case["expected"] == "unimplemented"
            assert all(isinstance(line, str) for line in case.get("proposalLines", []))
    folder = ROOT / channel
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "cases.json").write_text(json.dumps(cases, ensure_ascii=False, indent=2) + "\n")
    (folder / "NOTES.md").write_text(notes.strip() + "\n")


def point(distance_nm, bearing):
    angular = distance_nm * 1852 / 6371000
    lat, lon, az = map(math.radians, [BOSTON["latitude"], BOSTON["longitude"], bearing])
    next_lat = math.asin(math.sin(lat) * math.cos(angular) + math.cos(lat) * math.sin(angular) * math.cos(az))
    next_lon = lon + math.atan2(math.sin(az) * math.sin(angular) * math.cos(lat), math.cos(angular) - math.sin(lat) * math.sin(next_lat))
    return round(math.degrees(next_lat), 6), round(math.degrees(next_lon), 6)


def rounded(value, digits=2):
    if not value:
        return "0"
    scale = 10 ** (math.floor(math.log10(abs(value))) - digits + 1)
    number = round(value / scale) * scale
    return f"{number:.{max(0, -int(math.floor(math.log10(scale))))}f}"


def local(value, zone="America/New_York"):
    return value.astimezone(ZoneInfo(zone)).strftime("%H:%M")


def distance(lat, lon):
    a, b = math.radians(BOSTON["latitude"]), math.radians(lat)
    delta = math.radians(lon - BOSTON["longitude"])
    hav = math.sin((b-a)/2)**2 + math.cos(a)*math.cos(b)*math.sin(delta/2)**2
    miles = 2 * 6371.0088 * math.asin(math.sqrt(min(1, max(0, hav)))) / 1.609344
    az = math.degrees(math.atan2(math.sin(delta)*math.cos(b), math.cos(a)*math.sin(b)-math.sin(a)*math.cos(b)*math.cos(delta))) % 360
    direction = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][int((az+22.5)//45) % 8]
    return f"~{rounded(miles)} MI {direction} OF HOME"


def aircraft():
    profiles = [
        ("Commercial jet / complete identity", {"flight": "DEMO101", "r": "N101DM", "t": "A320", "alt_baro": 32000, "gs": 445, "track": 90}, "All available identity fields exercise the normal multipart layout"),
        ("Private piston / low and slow", {"flight": "N202DM", "r": "N202DM", "t": "C172", "alt_baro": 1600, "gs": 86, "track": 45}, "General aviation is eligible without an overhead projection"),
        ("Helicopter / neighborhood height", {"flight": "DEMO303", "r": "N303DM", "t": "R44", "category": "A7", "alt_baro": 650, "gs": 72, "track": 180}, "Rotorcraft category A7 is retained"),
        ("First-responder profile / supplied identity", {"flight": "MEDDEMO4", "r": "N404DM", "t": "H135", "category": "A7", "alt_baro": 1800, "gs": 121, "track": 315}, "Fictional medical-style callsign is source data; no mission inference is added to the card"),
        ("Business jet / fast regional transit", {"flight": "DEMO505", "r": "N505DM", "t": "C56X", "alt_baro": 24000, "gs": 392, "track": 270}, "Private fixed-wing identity with a longer type code"),
        ("Military transport profile", {"flight": "DEMORCH6", "r": "DEMO06", "t": "C130", "dbFlags": 1, "alt_baro": 13500, "gs": 271, "track": 135}, "Military flag is fixture metadata; the current card displays only supported fields"),
        ("Glider / no speed field", {"flight": None, "r": "N707DM", "t": "GLID", "alt_baro": 5100, "gs": None, "track": 225}, "Direction alone remains useful when speed is missing"),
        ("Ultralight / compact identity", {"flight": None, "r": "N808DM", "t": "ULAC", "alt_baro": 900, "gs": 43, "track": 0}, "Low reported altitude is valid airborne data"),
        ("Balloon / zero ground speed", {"flight": "DEMO809", "r": None, "t": "BALL", "alt_baro": 2200, "gs": 0, "track": None}, "Zero is a valid speed, not a missing value"),
        ("Anonymous non-ICAO track", {"hex": "~abc109", "type": "tisb_other", "flight": None, "r": None, "t": None, "alt_baro": 7600, "gs": 155, "track": 360}, "The ~ address prefix stays internal; the heading is NEARBY AIRCRAFT"),
        ("Registration only", {"flight": None, "r": "G-DEMO", "t": None, "alt_baro": 4100, "gs": 138, "track": 75}, "A registration can carry the identity without a callsign"),
        ("Callsign only / sparse but valid", {"flight": "DEMO1112", "r": None, "t": None, "alt_baro": None, "alt_geom": None, "gs": None, "track": None}, "No fabricated altitude, route, or flight number is added"),
        ("Type only / no flight identity", {"flight": None, "r": None, "t": "B738", "alt_baro": 28000, "gs": 420, "track": 300}, "TYPE becomes the source-backed identity anchor"),
        ("Position and observation only", {"flight": None, "r": None, "t": None, "alt_baro": None, "alt_geom": None, "gs": None, "track": None}, "The existing adapter allows this reduced nearby-aircraft card; review whether it has enough interest"),
        ("GNSS fallback after invalid barometric altitude", {"flight": "DEMO1515", "alt_baro": -2000, "alt_geom": 9300, "gs": 164, "track": 190}, "Out-of-range BARO is omitted and a valid GNSS altitude is labeled correctly"),
        ("Altitude absent / motion preserved", {"flight": "DEMO1616", "alt_baro": None, "alt_geom": None, "gs": 210, "track": 15}, "Optional altitude does not remove a fresh airborne track"),
        ("Invalid speed / compass survives", {"flight": "DEMO1717", "gs": -1, "track": 90, "alt_baro": 7000}, "Negative speed is omitted; TRAVELING E remains"),
        ("Invalid track / speed survives", {"flight": "DEMO1818", "gs": 200, "track": 361, "alt_baro": 10000}, "Invalid heading is omitted without inventing a direction"),
        ("Upper accepted speed boundary", {"flight": "DEMO1919", "gs": 1500, "track": 270, "alt_baro": 60000}, "Intentional adapter-limit fixture, not an ordinary aircraft performance claim"),
        ("Upper accepted altitude boundary", {"flight": "DEMO2020", "t": "BALL", "alt_baro": 100000, "gs": 12, "track": 35}, "Intentional 100000 ft boundary makes altitude wrapping visible"),
        ("Negative reported altitude", {"flight": "DEMO2121", "alt_baro": -1000, "gs": 90, "track": 165}, "Retains an accepted reported altitude; never calls it height above home"),
        ("Last-position fallback", {"flight": "DEMO2222", "lat": None, "lon": None, "seen_pos": None, "lastPosition": {"lat": 42.4, "lon": -71.0, "seen_pos": 90}, "alt_baro": 2300, "gs": 106, "track": 210}, "Fresh lastPosition is a legitimate source position"),
        ("Position at the freshness boundary", {"flight": "DEMO2323", "seen_pos": 180, "alt_baro": 36000, "gs": 480, "track": 120}, "Exactly 180 seconds old is still accepted; OBSERVED remains three minutes earlier"),
        ("Maximum identity lengths / continuation anchors", {"flight": "SYNTHETICFLT0123", "r": "N123456789012345", "t": "TESTTYPE", "alt_baro": 100000, "gs": 1500, "track": 315}, "Adapter-limit strings exercise identity and OBSERVED on every page; not real registration conventions"),
    ]
    cases = []
    for i, (label, patch, note) in enumerate(profiles):
        lat, lon = point(1 + i * 1.5, (i * 47) % 360)
        item = {"hex": f"ab{i:04x}", "type": "adsb_icao", "category": "A3",
                "flight": f"DEMO{i:04d}", "r": f"N{i:03d}DM", "t": "C172",
                "lat": lat, "lon": lon, "seen_pos": 2, "alt_baro": 5500, "gs": 110, "track": 45}
        item.update(patch)
        payload = {"now": int(clock(i).timestamp() * 1000), "msg": "No error", "ac": [item]}
        case = entry(i, label, payload, note=note + "; route enrichment deliberately omitted", urls=AIR_SOURCE, expected="card")
        case["provenance"] = "Synthetic ADSB.lol v2 fixture for the existing production parser; not a real flight"
        cases.append(case)
    negative = [
        ("Too old / position age 181 seconds", {"seen_pos": 181}, "empty", "Position exceeds the freshness gate"),
        ("Outside the search region", {"lat": point(50, 90)[0], "lon": point(50, 90)[1]}, "empty", "Fifty nautical miles is beyond the forty-nautical-mile region"),
        ("Ground vehicle is excluded", {"category": "C1", "alt_baro": "ground", "type": "adsb_icao_nt"}, "empty", "Ground emitter cannot become an aircraft card"),
        ("Invalid transponder identity", {"hex": "not-hex"}, "empty", "Malformed identity is excluded rather than displayed as a flight number"),
        ("Provider clock too far in the future", {}, "error", "Provider time is sixteen seconds ahead, beyond the accepted fifteen-second tolerance"),
        ("Provider reports an error", {}, "error", "A provider error envelope is an error, not an empty sky"),
    ]
    for i, (label, patch, expected, note) in enumerate(negative, 24):
        item = copy.deepcopy(cases[0]["input"]["ac"][0])
        item.update(patch)
        payload = {"now": int(clock(i).timestamp() * 1000) + (16000 if i == 28 else 0),
                   "msg": "upstream unavailable" if i == 29 else "No error", "ac": [item]}
        case = entry(i, label, payload, note=note, urls=AIR_SOURCE, expected=expected)
        case["provenance"] = "Synthetic ADSB.lol v2 boundary fixture for the existing production parser"
        cases.append(case)
    airports = {"BOS": (42.36294, -71.00639), "JFK": (40.6398, -73.7789),
                "LAX": (33.9425, -118.4081), "LHR": (51.4700, -0.4543),
                "SFO": (37.6190, -122.3750), "HNL": (21.3187, -157.9224)}
    for index, origin, destination in [(0, "BOS", "LAX"), (4, "BOS", "JFK"),
                                        (5, "BOS", "LHR"), (18, "SFO", "HNL")]:
        callsign = cases[index]["input"]["ac"][0]["flight"]
        cases[index]["listedRoutes"] = {callsign: {
            "origin": origin, "destination": destination,
            "origin_latitude": airports[origin][0], "origin_longitude": airports[origin][1],
            "destination_latitude": airports[destination][0], "destination_longitude": airports[destination][1]}}
        cases[index]["provenance"] += "; includes a synthetic normalized VRS cache result, not a live flight plan"
        cases[index]["note"] = cases[index]["note"].replace("route enrichment deliberately omitted", 
            "Top-level listedRoutes is a normalized cache fixture, outside the ADSB.lol raw payload; "
            + ("the SFO-HNL pair should fail the actual local plausibility check" if index == 18
               else "the actual enrichment code should append a LISTED route"))
        cases[index]["sourceUrls"].append("https://github.com/adsblol/vrs-standing-data")
    assert sum(case["expected"] == "card" for case in cases) == 24
    write("aircraft", cases, """
# Aircraft fixture notes

These 30 synthetic ADSB.lol v2 responses exercise the existing parser and aircraft-specific `fit_card`. They are not captured flights, routes, or coverage evidence. Use the fixed public Boston reference (42.36, -71.06; ZIP 02108; elevation 0; America/New_York). Each envelope uses the case's 16:00Z evaluation clock. There are 24 card cases, four empty selections, and two provider errors.

Four cases include top-level `listedRoutes` maps: three plausible Boston listings and an intentionally implausible SFO–HNL listing. These are synthetic normalized VRS cache results, outside the raw ADSB.lol payload. Run actual `route::enrich_aircraft` before `aircraft::fit_card`; no route is inferred from a callsign and none is a confirmed flight plan. The current implementation's 100-foot altitude rounding and optional-field behavior are deliberately preserved, even where the older behavioral spec differs. Eight-character source callsigns are usual; the final positive case intentionally exercises the adapter's longer accepted field limits.

Render questions:

- Do repeated identity and observation anchors make each multipart card understandable?
- Are the sparse position-only and type-only cards interesting enough to keep?
- Can BARO/GNSS and negative altitude be read without implying height above home?
- Does the US DST change on November 1 move the observation clock back one local hour without changing source age?
- Are high numeric boundary values readable, with no invented enrichment?

Regenerate these seven preview sets with `python3 docs/channel-previews/fixtures/aircraft/generate_preview_cases.py`: aircraft, city weather, daylight ledger, daylight twin/shadow, natural events, planetary vitals, and space. The solar/darkness and celestial-motion sets have separate generators. This generator creates documentation fixtures only and never imports a production adapter.
""")


def proposal_notes(title, contract, questions):
    return f"# {title} design proposal notes\n\nThese are 30 synthetic design dossiers, not output from a working production adapter, actual observations, or predictions for the displayed dates. Every case is expected=unimplemented. Only generic Card.fit is exercised by proposalLines.\n\n{contract}\n\nRender questions:\n\n" + "\n".join(f"- {question}" for question in questions) + "\n\nRegenerate with `python3 docs/channel-previews/fixtures/aircraft/generate_preview_cases.py`. No production code or live settings are changed.\n"


def duration(seconds):
    minutes = round(abs(seconds) / 60)
    return f"{minutes // 60}H {minutes % 60:02d}M"


def delta(seconds):
    sign = "+" if seconds >= 0 else "-"
    minutes, remaining = divmod(round(abs(seconds)), 60)
    return f"{sign}{minutes}M {remaining:02d}S"


def city_weather():
    presets = [
        ("MIAMI", "Miami, Florida, United States", "America/New_York", 25.77, -80.19, 27),
        ("AUBURN", "Auburn, Maine, United States", "America/New_York", 44.10, -70.23, 9),
        ("REYKJAVÍK", "Reykjavík, Iceland", "Atlantic/Reykjavik", 64.15, -21.94, 5),
        ("COPENHAGEN", "Copenhagen, Denmark", "Europe/Copenhagen", 55.68, 12.57, 11),
        ("GREEN VALLEY", "Green Valley, Arizona, United States", "America/Phoenix", 31.85, -110.99, 25),
        ("BERLIN", "Berlin, Germany", "Europe/Berlin", 52.52, 13.40, 10),
    ]
    # These icons are editorial shorthand for the fixture, not a replacement for WEATHER_TAXONOMY.
    symbols = {0: "☀", 1: "🌤", 2: "⛅", 3: "☁", 45: "🌫", 48: "🌫", 51: "🌧",
               53: "🌧", 55: "🌧", 56: "🌧", 57: "🌧", 61: "🌧", 63: "🌧", 65: "🌧",
               66: "🌧", 67: "🌧", 71: "❄", 73: "❄", 75: "❄", 77: "❄",
               80: "🌦", 81: "🌦", 82: "🌦", 85: "🌨", 86: "🌨", 95: "⛈", 96: "⛈", 99: "⛈"}
    labels = ["Warm Miami / cool Maine", "Reykjavík fog", "Copenhagen rain", "Clear desert morning",
              "Berlin overcast", "Light snow in Iceland", "Home comparison unavailable", "All six temperatures close",
              "Drizzle across northern cities", "Unknown city condition", "Auburn below freezing", "European clock-change eve",
              "Europe returns to standard time", "Green Valley stays on MST", "Heavy Icelandic snow", "Miami thunderstorms",
              "Equal-to-home comparison", "Negative Reykjavik temperature", "US clock-change eve", "US returns to standard time",
              "Missing Auburn temperature", "Freezing rain in Maine", "Ice grains in Iceland", "Copenhagen light showers",
              "Miami humid warmth", "Berlin rain showers", "Rime fog in Iceland", "Hail reported in Miami model code",
              "All city temperatures available / home absent", "Large north-south contrast"]
    cases = []
    for i, label in enumerate(labels):
        home = None if i in (6, 28) else 13 + (i % 5 - 2)
        cities, lines = [], ["ELSEWHERE"]
        for j, (name, identity, zone, lat, lon, base) in enumerate(presets):
            temp = base + ((i + 2 * j) % 7 - 3)
            code = [0, 2, 3, 61, 0, 3][j]
            overrides = {1: (2, 5, 45), 2: (3, 9, 63), 5: (2, 0, 71), 8: (3, 8, 53),
                         9: (5, 10, 999), 10: (1, -2, 0), 14: (2, -3, 75), 15: (0, 28, 95),
                         17: (2, -6, 3), 20: (1, None, 3), 21: (1, -1, 66), 22: (2, -2, 77),
                         23: (3, 9, 80), 24: (0, 31, 2), 25: (5, 8, 81), 26: (2, -2, 48),
                         27: (0, 27, 96), 29: (2, -7, 73)}
            if i in overrides and j == overrides[i][0]:
                _, temp, code = overrides[i]
            if i == 7:
                temp = 15 + (j % 3 - 1)
            if i == 16 and j == 1:
                temp = home
            is_day = 0 if j in (3, 5) and i >= 12 else 1
            response = {"latitude": lat, "longitude": lon, "timezone": zone,
                        "current_units": {"time": "unixtime", "interval": "seconds", "temperature_2m": "°C", "weather_code": "wmo code", "is_day": ""},
                        "current": {"time": int(clock(i).timestamp()), "interval": 900, "temperature_2m": temp, "weather_code": code, "is_day": is_day}}
            cities.append({"label": name, "identity": identity, "response": response})
            icon = symbols.get(code, "?")
            if not is_day and code in (0, 1, 2):
                icon = "☾"
            reading = "TEMP UNAVAILABLE" if temp is None else f"{round(temp * 1.8 + 32)}F/{temp}C"
            compare = "" if temp is None or home is None else f" {round((temp-home)*1.8):+d}F"
            lines.extend([f"{name} {local(clock(i), zone)}", f"{icon} {reading}{compare}"])
        payload = {"schema": "proposed.city_weather.aggregate.v1", "synthetic": True,
                   "homeTemperatureC": home, "cities": cities}
        cases.append(entry(i, label, payload, lines,
                           "Open-Meteo-shaped city responses in a proposed aggregate wrapper; all six fixed identities are retained. Generic fitting deliberately exposes whether the comparison needs a designed 3+3 layout.",
                           ["https://open-meteo.com/en/docs"]))
    write("city_weather", cases, proposal_notes("Elsewhere", "Input is a proposed aggregate wrapper containing six synthetic Open-Meteo current responses, in the exact catalog order. Temperatures and signed Fahrenheit differences are calculated consistently. ZoneInfo supplies real time-zone and DST formatting. At 16:00Z these six zones all share the home date, so this set cannot prove the +1D/−1D marker. Unknown conditions use a question mark; missing temperatures remain missing. A production adapter may omit an unavailable row reading more quietly than this design's TEMP UNAVAILABLE text.", ["Can all six cities fit in the intended two designed parts? The generic fit may create three; that is a design finding, not a production behavior.", "Does Reykjavík retain its accent and Green Valley remain legible?", "Are the comparison sign and F unit clear beside F/C temperatures?", "Do the two DST transitions change Europe and America independently?", "Should rime fog, freezing rain, and hail get small text qualifiers when icons overlap?"]))


def daylight_ledger():
    cases = []
    labels = ["Early autumn ledger", "Civil dawn variant", "Sunset countdown", "Longer yesterday", "A week of shortening",
              "Solar noon off the clock hour", "Minute rounding", "Seconds retained in change", "Wide weekly difference",
              "Dawn and dusk comparison", "Late October ledger", "European DST has no effect here", "US zone remains daylight time",
              "Compact total daylight", "Theoretical sunrise label", "Ten-hour threshold approaching", "Week comparison survives month end",
              "One date / one deterministic ledger", "Last day before US fallback", "Fallback does not create daylight",
              "Solar noon now reads before twelve", "Early sunset clock", "Civil twilight adds usable light", "Steady shrinking day",
              "Long nights approaching", "Rounded sunset countdown", "Near-equatorial short change", "Southern growing daylight",
              "Polar night / no sunrise", "Polar day / no sunset"]
    for i, label in enumerate(labels):
        now = clock(i)
        sunrise = now.replace(hour=10, minute=55) + timedelta(seconds=72*i)
        sunset = now.replace(hour=22, minute=7) - timedelta(seconds=90*i)
        day_seconds = int((sunset-sunrise).total_seconds())
        today_delta, week_delta = -162, -1134
        observer = dict(BOSTON)
        polar = None
        if i == 26:
            observer.update(postal_code="00000", latitude=0.0, longitude=-78.5, timezone="America/Guayaquil")
            sunrise, sunset = now.replace(hour=11, minute=58), now.replace(hour=0, minute=7) + timedelta(days=1)
            day_seconds, today_delta, week_delta = int((sunset-sunrise).total_seconds()), 1, 8
        elif i == 27:
            observer.update(postal_code="00000", latitude=-33.87, longitude=151.21, timezone="Australia/Sydney")
            local_day = now.astimezone(ZoneInfo(observer["timezone"])).date()
            sunrise = datetime.combine(local_day, time(5, 48), ZoneInfo(observer["timezone"])).astimezone(timezone.utc)
            sunset = datetime.combine(local_day, time(19, 33), ZoneInfo(observer["timezone"])).astimezone(timezone.utc)
            day_seconds, today_delta, week_delta = int((sunset-sunrise).total_seconds()), 112, 820
        elif i >= 28:
            observer.update(postal_code="00000", latitude=89 if i == 28 else -89, longitude=0, timezone="UTC")
            sunrise = sunset = None
            day_seconds, today_delta, week_delta = (0 if i == 28 else 86400), 0, 0
            polar = "night" if i == 28 else "day"
        solar_noon = sunrise + (sunset-sunrise)/2 if sunrise else now.replace(hour=12, minute=0)
        derived = {"sunriseUtc": iso(sunrise) if sunrise else None, "sunsetUtc": iso(sunset) if sunset else None,
                   "solarNoonUtc": iso(solar_noon), "daylightSeconds": day_seconds,
                   "yesterdayDaylightSeconds": day_seconds-today_delta, "sevenDaysAgoDaylightSeconds": day_seconds-week_delta,
                   "definition": "conventional apparent sunrise/sunset at solar center -0.833 degrees", "polarState": polar}
        payload = {"schema": "proposed.local.daylight_ledger.v1", "synthetic": True, "observer": observer, "derived": derived}
        zone = observer["timezone"]
        if polar:
            lines = ["THE DAYLIGHT LEDGER", "THE SUN STAYS BELOW" if polar == "night" else "THE SUN STAYS ABOVE", "THE HORIZON TODAY", "DAYLIGHT " + duration(day_seconds)]
        else:
            lines = ["THE DAYLIGHT LEDGER", "SUNRISE " + local(sunrise, zone), "SUNSET " + local(sunset, zone),
                     "SOLAR NOON " + local(solar_noon, zone), "DAYLIGHT " + duration(day_seconds),
                     delta(today_delta) + " TODAY", delta(week_delta) + " THIS WEEK"]
            if i in (1, 9, 22):
                derived.update(civilDawnUtc=iso(sunrise-timedelta(minutes=29)), civilDuskUtc=iso(sunset+timedelta(minutes=29)))
                lines.extend(["CIVIL DAWN " + local(sunrise-timedelta(minutes=29), zone), "CIVIL DUSK " + local(sunset+timedelta(minutes=29), zone)])
            if i in (2, 25):
                lines.append("SUNSET IN ~" + duration((sunset-now).total_seconds()))
        cases.append(entry(i, label, payload, lines, "Derived times are invented but internally consistent layout inputs, not an ephemeris calculation. UTC elapsed intervals govern duration and changes; polar/hemisphere scenarios explicitly override the observer.", SUN_SOURCE))
    write("daylight_ledger", cases, proposal_notes("The Daylight Ledger", "These proposed local-engine outputs use synthetic UTC rise/set instants and explicit elapsed durations. Boston's synthetic trend loses 162 seconds per day, including November 1; local clock formatting follows the actual zone. Final cases intentionally change observer to exercise equatorial, southern, and polar wording. They are not forecasts. The seven required content lines may need a designed pair at 6×22.", ["Can noon and total daylight share a readable row without hiding a required label?", "Does the weekly comparison earn its space?", "Is +0M 01S too precise for the nearly equatorial case?", "Are no-sunrise and no-sunset cases calm and clear?", "Does optional twilight crowd the main ledger?"]))


def daylight_twin_shadow():
    cases = []
    for i in range(30):
        now = clock(i)
        observer = dict(BOSTON)
        if i < 12:
            past = date(2026, 2, 28) - timedelta(days=i)
            future = date(2027, 2, 28) - timedelta(days=i)
            seconds = 162-i
            payload = {"schema": "proposed.local.daylight_twin.v1", "synthetic": True, "observer": observer,
                       "derived": {"branch": "shrinking", "pastOppositeBranchDate": str(past), "nextOppositeCrossingDate": str(future),
                                   "daylightSeconds": 40320-i*162, "daylightChangeSeconds": -seconds}}
            lines = ["TODAY HAS ABOUT THE SAME", "DAYLIGHT AS " + past.strftime("%B %d").upper().replace(" 0", " "), "",
                     "DAYS WILL NOT BE THIS LONG", "AGAIN UNTIL " + future.strftime("%B %d").upper().replace(" 0", " "), "",
                     f"DAYLIGHT SHRANK {seconds}", "SECONDS TODAY"]
            label = f"Seasonal twin / {past.strftime('%B %d')}"
            note = "The dates are synthetic opposite-branch targets for copy review, not computed twins. Blank lines intentionally separate the two ideas; generic fit must reveal if pagination breaks those groups."
        elif i < 15:
            observer.update(postal_code="00000", latitude=-33.87, longitude=151.21, timezone="Australia/Sydney")
            past, future = date(2026, 2, 15)-timedelta(days=i-12), date(2027, 2, 15)-timedelta(days=i-12)
            seconds = 105+i
            payload = {"schema": "proposed.local.daylight_twin.v1", "synthetic": True, "observer": observer,
                       "derived": {"branch": "growing", "pastOppositeBranchDate": str(past), "nextOppositeCrossingDate": str(future),
                                   "daylightSeconds": 47500+i*110, "daylightChangeSeconds": seconds}}
            lines = ["TODAY HAS ABOUT THE SAME", "DAYLIGHT AS " + past.strftime("%B %d").upper(), "",
                     "DAYS WILL NOT BE THIS SHORT", "AGAIN UNTIL " + future.strftime("%B %d").upper(), "",
                     f"DAYLIGHT GREW {seconds}", "SECONDS TODAY"]
            label, note = f"Southern growing twin / {i-11}", "Explicit southern observer; growing-day language reverses the crossing direction. Dates remain proposed engine output."
        else:
            altitudes = [32, 45, 60, 25, 12, 7, 3, 1, 0, -2, -12, 89, 30, 18, 40]
            azimuths = [160, 180, 210, 135, 225, 250, 265, 275, 280, 290, 300, 0, 90, 180, 240]
            altitude, azimuth = altitudes[i-15], azimuths[i-15]
            # Observer overrides make nighttime geometry explicit rather than a claim about Boston at noon.
            if altitude <= 0:
                observer.update(postal_code="00000", latitude=35.68, longitude=139.69, timezone="Asia/Tokyo")
            length = 1/math.tan(math.radians(altitude)) if altitude > 0 else None
            bearing = (azimuth+180)%360
            direction = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][int((bearing+22.5)//45)%8]
            payload = {"schema": "proposed.local.shadow.v1", "synthetic": True, "observer": observer,
                       "derived": {"sunAltitudeDegrees": altitude, "sunAzimuthDegrees": azimuth, "postHeightM": 1,
                                   "shadowLengthM": length, "shadowBearingDegrees": bearing}, "cloudCoverPercent": 95 if i == 29 else None}
            if altitude <= 0:
                lines = ["THE SHADOW CLOCK", "THE SUN IS BELOW", "THE HORIZON"] if altitude < 0 else ["THE SHADOW CLOCK", "THE SUN IS ON", "THE HORIZON"]
            elif altitude < 5:
                lines = ["THE SHADOW CLOCK", "A 1 M POST WOULD CAST", "A VERY LONG SHADOW", "TOWARD " + direction]
            else:
                formatted = f"{length:.2f}" if length < 0.1 else f"{length:.1f}"
                lines = ["THE SHADOW CLOCK", "A 1 M POST WOULD CAST", f"A {formatted} M SHADOW", "TOWARD " + direction, "ON LEVEL GROUND"]
            label = f"Shadow / altitude {altitude} degrees" + (" / cloud does not cancel geometry" if i == 29 else "")
            note = "Solar angle is an explicit synthetic geometry input, not an ephemeris prediction for this observer/time. Shadow length and opposite bearing are calculated from it; near-horizon lengths stay qualitative."
        cases.append(entry(i, label, payload, lines, note, SUN_SOURCE))
    write("daylight_twin_shadow", cases, proposal_notes("Daylight Twin / Shadow", "Two proposed local contracts distinguish seasonal crossings from instantaneous shadow geometry. Twin dates are placeholder engine outputs with the required past/future branch meanings; no search algorithm is implemented. Shadow arithmetic uses height/tan(altitude), with opposite azimuth, and no numerical shadow below the horizon. Low-Sun values use words. The 89° case is deliberately a geometry-limit input, not Boston's noon Sun. A cloud-heavy case retains hypothetical geometry.", ["Do the blank lines survive generic fitting, and should twin copy instead be authored as two intentional parts?", "Is the past versus next-season distinction evident at a glance?", "Does a 0.02 m near-zenith shadow deserve a simpler phrase?", "Would full direction words be clearer than compass abbreviations?", "A solstice turning-point proposal still needs a separate date window; these dates do not imply a Boston solstice."]))


def natural_events():
    places = [
        ("volcanoes", "Volcanoes", "ETNA", "SICILY", 37.75, 14.99),
        ("severeStorms", "Severe Storms", "STORM ALPHA", "NORTH ATLANTIC", 32.0, -50.0),
        ("wildfires", "Wildfires", "CEDAR CREEK FIRE", "OREGON", 44.1, -122.2),
        ("seaLakeIce", "Sea and Lake Ice", "ICEBERG PREVIEW", "SOUTHERN OCEAN", -62.0, -48.0),
        ("volcanoes", "Volcanoes", "KILAUEA", "HAWAII", 19.42, -155.29),
        ("dustHaze", "Dust and Haze", "DUST PLUME", "WESTERN SAHARA", 24.0, -13.0),
        ("severeStorms", "Severe Storms", "STORM BETA", "WESTERN PACIFIC", 18.0, 138.0),
        ("wildfires", "Wildfires", "RIDGE FIRE", "BRITISH COLUMBIA", 54.0, -124.0),
        ("volcanoes", "Volcanoes", "SAKURAJIMA", "JAPAN", 31.59, 130.66),
        ("floods", "Floods", "RIVER FLOODING", "LOWER MEKONG", 12.0, 105.0),
        ("seaLakeIce", "Sea and Lake Ice", "ICE SHELF RECORD", "ANTARCTICA", -74.0, -105.0),
        ("volcanoes", "Volcanoes", "POPOCATEPETL", "CENTRAL MEXICO", 19.02, -98.63),
        ("landslides", "Landslides", "SLOPE MOVEMENT", "SOUTHERN ALASKA", 60.0, -145.0),
        ("wildfires", "Wildfires", "PINE BASIN FIRE", "IDAHO", 44.5, -114.5),
        ("volcanoes", "Volcanoes", "REYKJANES RECORD", "ICELAND", 63.89, -22.27),
        ("severeStorms", "Severe Storms", "STORM GAMMA", "INDIAN OCEAN", -12.0, 75.0),
        ("dustHaze", "Dust and Haze", "DESERT DUST", "ARABIAN PENINSULA", 23.0, 47.0),
        ("volcanoes", "Volcanoes", "FUEGO", "GUATEMALA", 14.47, -90.88),
        ("wildfires", "Wildfires", "COAST RANGE FIRE", "NORTHERN CALIFORNIA", 40.1, -123.4),
        ("seaLakeIce", "Sea and Lake Ice", "ICEBERG TRACK", "WEDDELL SEA", -65.0, -42.0),
        ("volcanoes", "Volcanoes", "MOUNT EREBUS", "ROSS ISLAND", -77.53, 167.17),
        ("floods", "Floods", "FLOOD RECORD", "EASTERN AUSTRALIA", -28.0, 151.0),
        ("severeStorms", "Severe Storms", "STORM DELTA", "EASTERN PACIFIC", 16.0, -120.0),
        ("volcanoes", "Volcanoes", "GREAT SITKIN", "ALEUTIAN ISLANDS", 52.08, -176.13),
        ("wildfires", "Wildfires", "LONG VALLEY COMPLEX", "WESTERN UNITED STATES", 40.0, -120.0),
        ("volcanoes", "Volcanoes", "RECENT CLOSED RECORD", "SICILY", 37.75, 14.99),
        ("severeStorms", "Severe Storms", "LATEST TRACK POINT", "NORTH ATLANTIC", 35.0, -48.0),
        ("volcanoes", "Volcanoes", "STALE GEOMETRY", "JAPAN", 31.59, 130.66),
        ("wildfires", "Wildfires", "INVALID GEOMETRY", "UNSPECIFIED", 95.0, -122.0),
        ("volcanoes", "Volcanoes", "EMPTY PROVIDER POOL", "", 0.0, 0.0),
    ]
    cases = []
    for i, (category, category_title, name, place, lat, lon) in enumerate(places):
        age_days = i % 10 if i < 24 else [14, 8, 2, 31, 1, 0][i-24]
        at = clock(i)-timedelta(days=age_days, hours=3)
        geometry = {"type": "Point", "coordinates": [lon, lat]}
        properties = {"id": f"PREVIEW_{i+1:03d}", "title": f"Synthetic {name.lower()} record",
                      "description": "Synthetic layout scenario; this is not a reported event",
                      "link": f"https://example.invalid/eonet/PREVIEW_{i+1:03d}",
                      "closed": iso(at+timedelta(days=2)) if i == 25 else None, "date": iso(at),
                      "magnitudeValue": None, "magnitudeUnit": None, "magnitudeDescription": None,
                      "categories": [{"id": category, "title": category_title}],
                      "sources": [{"id": "EO", "url": "https://example.invalid/synthetic-event"}]}
        note = "All event identities and reports are synthetic. Display names are short editorial labels; no live activity, severity, movement, or ash-height claim is inferred. Distance is a rounded point-to-home great-circle value."
        if i == 24:
            geometry = {"type": "Polygon", "coordinates": [[[lon-0.3, lat-0.2], [lon+0.3, lat-0.2], [lon+0.3, lat+0.2], [lon-0.3, lat+0.2], [lon-0.3, lat-0.2]]]}
            note += " This simple symmetric polygon uses its bounding-box center as the documented representative point; the distance is not to a fire perimeter."
        if i == 26:
            geometry = {"type": "LineString", "coordinates": [[lon-4, lat-2], [lon-2, lat-1], [lon, lat]]}
            properties.pop("date")
            properties["geometryDates"] = [iso(at-timedelta(days=2)), iso(at-timedelta(days=1)), iso(at)]
            note += " Use the coordinate paired with the latest geometryDates entry; do not infer storm speed or direction from this proposal."
        feature = {"type": "Feature", "properties": properties, "geometry": geometry}
        payload = {"type": "FeatureCollection", "features": [] if i == 29 else [feature]}
        lines = ["EARTH IN MOTION", category_title.upper(), name, place, distance(lat, lon),
                 "RECENT RECORD" if age_days < 7 else "RECORDED " + at.strftime("%b %d").upper()]
        if i >= 27:
            lines = []
            note += " Proposed behavior: skip this channel because the geometry is stale, invalid, or absent; never display an all-clear message."
        elif i == 25:
            lines[-1] = "RECENT CLOSED RECORD"
            note += " EONET closed status is retained without treating its timestamp as an exact real-world ending."
        cases.append(entry(i, f"{category_title} / {name.title()}", payload, lines, note,
                           ["https://eonet.gsfc.nasa.gov/docs/v3"]))
    write("natural_events", cases, proposal_notes("Earth in Motion", "Input uses the NASA EONET v3 GeoJSON FeatureCollection form. Point and Polygon geometries have a properties.date; the track example uses a LineString with matching geometryDates. All IDs, names, dates, and source records are synthetic; example.invalid makes fake source links unmistakable. The final three cases propose skipping stale (>30 days), invalid, or empty geometry. Distances use the fixed public Boston reference. Category rotation and two-hour repeat history are intentions, not exercised by this static formatter.", ["Are category, event, place, and age distinguishable without extra punctuation?", "Does the longer wildfire name wrap cleanly while keeping its place attached?", "Should RECENT RECORD be shorter or omitted when a date already provides context?", "Does the polygon case avoid implying distance to a perimeter?", "Do calm storm/fire cards stay factual without an alarming visual treatment?"]))


def planetary_vitals():
    labels = ["Quiet magnetic field", "Slightly unsettled field", "Active field", "Kp five / G1 context", "Kp six / G2 context",
              "Kp seven / G3 context", "Kp eight / G4 context", "Kp nine / G5 context", "Missing CO2 / other lines survive",
              "Missing Kp / other lines survive", "Only local orbit remains", "CO2 missing-value sentinel", "Older weekly CO2 is still labeled",
              "Kp just inside one-day window", "Kp older than one day omitted", "Fractional Kp stays fractional", "CO2 nearest whole ppm",
              "Small weekly CO2 change", "Sun distance to a tenth million miles", "Earth orbital-speed variant", "Five valid CO2 days",
              "Single valid CO2 day", "Zero valid CO2 days", "Kp malformed numeric field", "Kp future timestamp", "Unsorted Kp rows",
              "Two weekly readings / select latest valid", "Newest weekly reading missing", "Sparse card with CO2 and distance", "All three compact lines"]
    kp_values = [1, 3, 4, 5, 6, 7, 8, 9, 2, None, None, 1, 2, 3, 4, 2.67, 0.33, 1.67, 2, 3.33, 2, 1, 1, "bad", 3, 4, 1, 2, None, 0]
    cases = []
    for i, label in enumerate(labels):
        now = clock(i)
        week = (now-timedelta(days=8+(i%7))).date()
        ppm = 423.1 + i*0.07
        count = 1 if i == 21 else (0 if i == 22 else 5 if i == 20 else 7)
        if i in (8, 10):
            ppm = None
        if i in (11, 22):
            ppm = -999.99
        if i == 12:
            week -= timedelta(days=35)
        year_length = (date(week.year+1, 1, 1)-date(week.year, 1, 1)).days
        decimal_year = week.year+(week-date(week.year, 1, 1)).days/year_length
        co2_text = None if ppm is None else ("# SYNTHETIC NOAA GML weekly-layout fixture; not a measurement\n"
                    "# year month day decimal_year ppm days year_ago ten_years_ago increase_since_1800\n"
                    f"{week.year} {week.month} {week.day} {decimal_year:.4f} {ppm:.2f} {count} 420.00 404.00 140.00\n")
        kp = kp_values[i]
        kp_age = timedelta(hours=23, minutes=59) if i == 13 else timedelta(hours=25) if i == 14 else timedelta(hours=-2) if i == 24 else timedelta(hours=1)
        kp_at = now-kp_age
        kp_rows = [["time_tag", "Kp", "a_running", "station_count"]]
        if kp is not None:
            kp_rows.append([kp_at.strftime("%Y-%m-%d %H:%M:%S"), str(kp), "0", "8"])
        if i == 25:
            kp_rows += [[(kp_at-timedelta(hours=3)).strftime("%Y-%m-%d %H:%M:%S"), "2", "0", "8"]]
        if i in (26, 27):
            newer = week+timedelta(days=7)
            new_ppm = -999.99 if i == 27 else ppm+0.8
            co2_text += f"{newer.year} {newer.month} {newer.day} {newer.year+(newer-date(newer.year,1,1)).days/year_length:.4f} {new_ppm:.2f} {0 if i==27 else 7} 420.00 404.00 140.00\n"
            if i == 26:
                ppm, week = new_ppm, newer
        distance_million_miles = 92.6-i*0.023
        speed_km_s = 29.8+i*0.01
        payload = {"schema": "proposed.planetary_vitals.aggregate.v1", "synthetic": True,
                   "co2WeeklyText": co2_text, "kpResponse": kp_rows,
                   "derived": {"earthSunDistanceKm": round(distance_million_miles*1_000_000*1.609344), "orbitalSpeedKmS": speed_km_s},
                   "kpWordMap": {"below3": "QUIET", "3toBelow4": "UNSETTLED", "4toBelow5": "ACTIVE", "5andAbove": "GEOMAGNETIC STORM"}}
        lines = ["PLANETARY VITALS"]
        if ppm is not None and ppm > 0 and count > 0:
            lines.extend([f"MAUNA LOA CO₂ ~{round(ppm)} PPM", "WEEK OF " + week.strftime("%b %d").upper()])
        lines.append(f"SUN ~{distance_million_miles:.1f}M MI AWAY")
        if isinstance(kp, (int, float)) and 0 <= kp <= 9 and timedelta(0) <= kp_age <= timedelta(days=1):
            word = "QUIET" if kp < 3 else "UNSETTLED" if kp < 4 else "ACTIVE" if kp < 5 else "GEOMAGNETIC STORM"
            lines.append(f"KP {kp:g} / {word}")
        if i == 19:
            lines.append(f"ORBIT ~{round(speed_km_s*3600/1.609344):,} MPH")
        cases.append(entry(i, label, payload, lines, "Synthetic NOAA-shaped raw fragments plus explicit proposed local orbital values. Missing/sentinel observations are omitted, never zeroed. Kp wording describes the planetary index, not local aurora visibility.",
                           ["https://gml.noaa.gov/webdata/ccgg/trends/co2/co2_weekly_mlo.txt", "https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json", "https://www.swpc.noaa.gov/products/planetary-k-index"]))
    write("planetary_vitals", cases, proposal_notes("Planetary Vitals", "The proposed aggregate wraps synthetic NOAA GML weekly text, NOAA SWPC Kp table rows, and local derived orbital quantities. It is not an implemented provider contract. CO₂ values are invented layout samples; the -999.99 sentinel and zero valid-day count mean missing. Newest valid weekly data wins; old CO₂ stays dated rather than becoming falsely current. Kp older than 24 hours, future-dated, malformed, or absent is omitted. Proposed short wording is QUIET below 3, UNSETTLED at 3..<4, ACTIVE at 4..<5, and GEOMAGNETIC STORM at 5+; this is not a local aurora forecast. Optional speed is explicitly an input, not a live measurement.", ["Does the week label help without becoming a diagnostics footer?", "Is CO₂ readable in the board glyph set?", "Can GEOMAGNETIC STORM fit without dominating this quiet comparison?", "Are one- and two-line partial cards intentional enough?", "Should fractional Kp be rounded to one decimal for a calmer display?"]))


def space():
    scenarios = [
        ("ISS / high daylight pass", "ISS", 408, 81, 25, True, "geometric"),
        ("ISS / threshold daylight pass", "ISS", 412, 60, 24, True, "geometric"),
        ("ISS / eastward daylight transit", "ISS", 415, 72, 22, True, "geometric"),
        ("ISS / near zenith", "ISS", 409, 89, 26, True, "geometric"),
        ("ISS / evening visually promising", "ISS", 418, 52, -9, True, "visual"),
        ("ISS / visual elevation threshold", "ISS", 411, 30, -10, True, "visual"),
        ("ISS / observer darkness threshold", "ISS", 416, 42, -6, True, "visual"),
        ("ISS / cloudy but eligible", "ISS", 410, 58, -13, True, "visual"),
        ("ISS / two modes select one pass", "ISS", 407, 70, -12, True, "both"),
        ("ISS / four-day elements", "ISS", 417, 65, 20, True, "geometric"),
        ("ISS / nearly seven-day elements", "ISS", 419, 74, 18, True, "geometric"),
        ("Tiangong / explicitly enabled daylight", "TIANGONG", 389, 68, 22, True, "geometric"),
        ("Tiangong / explicitly enabled night", "TIANGONG", 391, 45, -15, True, "visual"),
        ("ISS / west-to-east direction", "ISS", 405, 75, 15, True, "geometric"),
        ("ISS / southwest-to-northeast direction", "ISS", 413, 83, 16, True, "geometric"),
        ("ISS / moving south-east", "ISS", 421, 61, 17, True, "geometric"),
        ("ISS / approximate height only", "ISS", 422, 76, 19, True, "geometric"),
        ("ISS / modest recomputation shift", "ISS", 414, 69, 23, True, "geometric"),
        ("ISS / closest approach thirty seconds away", "ISS", 408, 78, 21, True, "geometric"),
        ("ISS / local clock after fallback", "ISS", 412, 66, 20, True, "geometric"),
        ("ISS / stable fact variant", "ISS", 416, 80, 19, True, "geometric"),
        ("Tiangong / lower supplied orbital height", "TIANGONG", 375, 67, 21, True, "geometric"),
        ("ISS / late near-approach card", "ISS", 417, 82, 22, True, "geometric"),
        ("ISS / weather missing does not disable", "ISS", 409, 44, -14, True, "visual"),
        ("ISS / observer too bright for visual mode", "ISS", 411, 50, -3, True, "visual"),
        ("ISS / satellite in shadow", "ISS", 414, 50, -12, False, "visual"),
        ("ISS / below geometric threshold", "ISS", 412, 59, 18, True, "geometric"),
        ("ISS / elements older than seven days", "ISS", 410, 72, 22, True, "geometric"),
        ("Tiangong / disabled by default", "TIANGONG", 390, 71, 20, True, "geometric"),
        ("ISS / next pass too far away to interrupt", "ISS", 407, 84, 18, True, "geometric"),
    ]
    cases = []
    for i, (label, craft, height, elevation, sun, sunlit, mode) in enumerate(scenarios):
        now = clock(i)
        observer = dict(BOSTON)
        if sun < 0:
            observer.update(postal_code="00000", latitude=35.68, longitude=139.69, timezone="Asia/Tokyo")
        element_age = timedelta(days=4) if i == 9 else timedelta(days=6, hours=23) if i == 10 else timedelta(days=8) if i == 27 else timedelta(hours=3)
        epoch = now-element_age
        culmination = now+timedelta(seconds=600 if i == 29 else -15 if i == 22 else 30)
        norad = 25544 if craft == "ISS" else 48274
        source = {"OBJECT_NAME": "ISS (ZARYA)" if craft == "ISS" else "CSS (TIANHE)",
                  "OBJECT_ID": "1998-067A" if craft == "ISS" else "2021-035A", "EPOCH": epoch.strftime("%Y-%m-%dT%H:%M:%S.000000"),
                  "MEAN_MOTION": 15.5 if craft == "ISS" else 15.6, "ECCENTRICITY": 0.00035,
                  "INCLINATION": 51.64 if craft == "ISS" else 41.47, "RA_OF_ASC_NODE": 135.0+i,
                  "ARG_OF_PERICENTER": 70.0, "MEAN_ANOMALY": 30.0+i,
                  "EPHEMERIS_TYPE": 0, "CLASSIFICATION_TYPE": "U", "NORAD_CAT_ID": norad,
                  "ELEMENT_SET_NO": 999, "REV_AT_EPOCH": 1000+i, "BSTAR": 0.00012,
                  "MEAN_MOTION_DOT": 0.00011, "MEAN_MOTION_DDOT": 0}
        directions = ["W TO E", "SW TO NE", "NW TO SE", "MOVING EAST", "MOVING SOUTH"]
        direction = directions[i%len(directions)]
        derived = {"passId": f"preview:{norad}:{iso(culmination)}", "culminationUtc": iso(culmination),
                   "maxElevationDegrees": elevation, "heightKm": height, "observerSunAltitudeDegrees": sun,
                   "sunlitAboveHorizon": sunlit, "directionLabel": direction, "mode": mode,
                   "cloudCoverPercent": 92 if i == 7 else None}
        if i == 17:
            derived["previousCulminationUtc"] = iso(culmination-timedelta(seconds=12))
        payload = {"schema": "proposed.space.pass_preview.v1", "synthetic": True, "observer": observer,
                   "gpResponse": [source], "enabled": {"iss": True, "tiangong": craft == "TIANGONG" and i != 28,
                                                       "geometric": mode in ("geometric", "both"), "visual": mode in ("visual", "both")},
                   "derivedPass": derived}
        title = "DAYLIGHT PASS" if mode == "geometric" and sun > 0 else "POTENTIALLY VISIBLE"
        lines = [craft + " NEARLY OVERHEAD" if elevation >= 75 else craft + " PASSING NEARBY", title,
                 f"~{round(height/1.609344)} MI ABOVE EARTH", direction]
        if i == 7:
            lines.append("CLOUDY HERE")
        if i == 20:
            lines += ["A LAP OF EARTH", "IN ABOUT 90 MINUTES"]
        if i == 22:
            lines[0] = "ISS JUST PASSED CLOSEST"
        if i >= 24:
            lines = []
        note = "Synthetic CelesTrak GP JSON-shaped orbital elements and separately supplied hypothetical pass outputs. They are not propagated together and must not be treated as a real prediction. The mode does not guarantee naked-eye visibility."
        if i == 8:
            note += " Both modes refer to one pass ID and should yield one interrupt."
        if i == 17:
            note += " A twelve-second recomputation shift should remain the same pass for deduplication; this dossier does not execute that policy."
        if i >= 24:
            note += " Proposed behavior: no interrupt because the applicable eligibility, freshness, enablement, or trigger-time condition fails."
        urls = ["https://celestrak.org/NORAD/documentation/gp-data-formats.php", "https://rhodesmill.org/skyfield/earth-satellites.html"]
        if i == 20:
            urls.append("https://www.nasa.gov/international-space-station/space-station-facts-and-figures/")
        cases.append(entry(i, label, payload, lines, note, urls))
    write("space", cases, proposal_notes("Spacecraft Pass", "Input is an explicitly proposed wrapper: GP response shape follows CelesTrak JSON/OMM fields, while derivedPass is separately invented. No SGP4/Skyfield propagator or production pass adapter is added. The orbital fields must never be used to assert that the invented pass occurs. Visual cases override the public observer to Tokyo so the stated late-night setting is clear; all angles remain hypothetical. First 24 entries have proposed cards; last six have intentional no-card proposals. ISS/Tiangong are the only spacecraft. Source-backed stable ISS fact: about one orbit per 90 minutes.", ["Does DAYLIGHT PASS prevent viewers from mistaking geometry for a viewing promise?", "Is POTENTIALLY VISIBLE too long for a calm single card?", "Should low-elevation passes say PASSING NEARBY rather than OVERHEAD?", "Can name, height, direction, and one small fact fit a single 45-second interrupt?", "Do the six no-card cases make eligibility gaps visible privately without inventing board warnings?"]))


if __name__ == "__main__":
    aircraft()
    city_weather()
    daylight_ledger()
    daylight_twin_shadow()
    natural_events()
    planetary_vitals()
    space()
