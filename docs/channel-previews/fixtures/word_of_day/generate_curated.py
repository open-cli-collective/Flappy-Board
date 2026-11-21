#!/usr/bin/env python3
"""Rebuild only the four curated preview fixture sets; never edit the live pack.

Run from anywhere with Python 3. Source evidence is browser-verified metadata,
not a dictionary/Met API response. Fiction is deliberately admitted only here.
"""
import copy
import datetime as dt
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
FIXTURES = HERE.parent
REPO = FIXTURES.parents[2]
START = dt.date(2026, 10, 13)
CHECKED = "2026-10-13"
FICTION = "SYNTHETIC LAYOUT FIXTURE - not factual or publishable"
SEED = json.loads((REPO / "content/seed.json").read_text())["records"]

# Word | part of speech | original gloss | original, source-supported hook.
# The source for every new word is its official Merriam-Webster entry.
WORD_DATA = """
zugzwang|NOUN|IN CHESS, HAVING TO MOVE WHEN EVERY MOVE HURTS|ITS GERMAN ROOTS JOIN PULLING WITH COMPULSION
susurrus|NOUN|A LOW SOUND OF WHISPERING OR RUSTLING|FROM A LATIN WORD FOR A HUM OR WHISPER
liminal|ADJ|AT THE IN-BETWEEN STAGE OF A CHANGE|ITS LATIN ROOT IS A THRESHOLD
numinous|ADJ|FILLED WITH A SENSE OF DIVINE PRESENCE|LATIN NUMEN COULD MEAN A NOD OR DIVINE WILL
ineffable|ADJ|BEYOND WHAT WORDS CAN EXPRESS|ITS LATIN PARTS MEAN NOT ABLE TO BE SPOKEN
serendipity|NOUN|THE LUCK OF FINDING A GOOD THING YOU DID NOT SEEK|WALPOLE NAMED IT AFTER THE PRINCES OF SERENDIP
defenestration|NOUN|SENDING SOMEONE OR SOMETHING OUT THROUGH A WINDOW|LATIN FENESTRA MEANS WINDOW
flibbertigibbet|NOUN|A FRIVOLOUS PERSON WHO FLITS FROM THING TO THING|THE WORD WAS SHAPED TO SOUND LIKE IDLE CHATTER
widdershins|ADV|IN THE DIRECTION OPPOSITE TO A CLOCK'S HANDS|IT ONCE MEANT GOING THE WRONG WAY MORE BROADLY
borborygmus|NOUN|THE NOISE OF GAS RUMBLING THROUGH THE INTESTINES|ITS GREEK ANCESTOR WAS A VERB FOR RUMBLING
scintilla|NOUN|THE TINIEST HINT OF SOMETHING|THE LATIN WORD MEANT A SPARK
mellifluous|ADJ|FLOWING SMOOTHLY AND RICHLY, AS A VOICE MIGHT|ITS LATIN ROOTS JOIN HONEY WITH FLOWING
lacuna|NOUN|A PLACE WHERE A PIECE OF THE WHOLE IS MISSING|THE LATIN WORD COULD MEAN A PIT, GAP OR POOL
quiddity|NOUN|THE ESSENCE THAT MAKES A THING WHAT IT IS|IT CAN ALSO NAME A QUIBBLE OR A PERSONAL QUIRK
syzygy|NOUN|THREE HEAVENLY BODIES IN AN ALMOST STRAIGHT LINE|ITS GREEK ROOTS DESCRIBE BEING YOKED TOGETHER
lilt|NOUN|A LIVELY RHYTHM IN A VOICE, TUNE OR MOVEMENT|
aeon|NOUN|A STRETCH OF TIME TOO VAST TO MEASURE EASILY|A CHIEFLY BRITISH SPELLING OF EON
torque|NOUN|THE TURNING EFFECT OF A FORCE|LATIN TORQUERE MEANS TO TWIST
gossamer|ADJ|AS LIGHT AND DELICATE AS A FILM OF SPIDER SILK|THE NOUN CAME FIRST: COBWEBS FLOATING IN THE AIR
obdurate|ADJ|HARD TO PERSUADE AND UNWILLING TO SOFTEN|IT SHARES A LATIN ROOT WITH DURABLE: HARD
penumbra|NOUN|THE PARTLY LIT REGION BESIDE A DEEPER SHADOW|
ersatz|ADJ|IMITATION, USUALLY WITH SOMETHING LOST|BORROWED FROM A GERMAN WORD FOR A SUBSTITUTE
tintinnabulation|NOUN|THE SOUND OF BELLS, OR A JINGLE THAT RECALLS THEM|ITS LATIN ANCESTOR IMITATES A BELL'S RING
limerence|NOUN|THE EUPHORIC INFATUATION OF EARLY ROMANCE|PSYCHOLOGIST DOROTHY TENNOV INVENTED THE WORD
ephemeral|ADJ|HERE FOR ONLY A BRIEF WHILE|ITS GREEK ANCESTOR MEANT LASTING A DAY
cerulean|ADJ|BLUE IN THE WAY A CLEAR SKY IS BLUE|FROM LATIN CAERULEUS, MEANING DARK BLUE
""".strip()

# These six are new, real catalogue-based records after three unchanged seeds.
# All dates and uncertain attributions are preserved; hooks are paraphrases.
MET_REAL = [
    ("207038", "A CHARIOT THAT WALKS", [
        "THE MET/A CHARIOT THAT WALKS", "BRITAIN/CIRCA 1760-70", "",
        "A SPRING DROVE THE WHEELS & BOBBING HORSES",
        "TURN THE LEAD PAIR TO STEER THE CHARIOT",
        "GILT BRONZE & BRILLIANTS"],
     "Catalogue confirms circa 1760-70, British, gilt bronze and brilliants; spring propulsion, bobbing pairs of horses and steering by the lead pair. No maker is asserted."),
    ("196403", "AN EAGLE WITH CLOCKWORK", [
        "THE MET/AN EAGLE WITH CLOCKWORK", "AUGSBURG/CIRCA 1630", "",
        "AN AUTOMATON CLOCK IN THE SHAPE OF AN EAGLE",
        "GILDED BRASS ABOVE AN EBONY-VENEERED BASE",
        "INSIDE: BRASS & IRON"],
     "Catalogue confirms an eagle-form automaton clock, German/Augsburg, circa 1630; gilded brass case, ebony and ebony veneer on fruitwood, brass and iron movement. No movement claim beyond classification is added."),
    ("923639", "A POCKET-SIZED SKY", [
        "THE MET/A POCKET-SIZED SKY", "ASTROLABE/1462", "",
        "A STAR MAP ON ONE SIDE; AN ANGEL ON THE OTHER",
        "ITS MAKER JOHN MAY HAVE BEEN REGIOMONTANUS",
        "COPPER ALLOY/GERMAN OR ITALIAN"],
     "Catalogue confirms 1462, copper alloy, German or Italian, front star map and reverse angel. Attributing the inscribed maker John to Regiomontanus remains qualified. Height with ring is 13.5 cm, supporting the original compact-size headline."),
    ("207039", "A TINY GRAND ENTRANCE", [
        "THE MET/A TINY GRAND ENTRANCE", "JAMES COX/LONDON/1766", "",
        "THIS JEWELED CHARIOT CARRIES A CLOCK",
        "A HIDDEN SPRING PROPELLED THE WHOLE THING",
        "TWO BIRDS ON SPRINGS ARE NOW MISSING"],
     "Catalogue confirms James Cox, British/London, 1766, jewelled chariot with clock, spring and fusee propulsion, and missing birds on spiral springs. The European depiction of a Chinese attendant is not presented as a Chinese-made object."),
    ("451699", "TIME WRITTEN IN BRASS", [
        "THE MET/TIME WRITTEN IN BRASS", "PLANISPHERIC ASTROLABE/1654-55", "",
        "MUHAMMAD ZAMAN AL-MUNAJJIM AL-ASTURLABI",
        "BRASS & STEEL/ATTRIBUTED TO MASHHAD, IRAN",
        "GOOD FOR TELLING TIME; TOO SMALL FOR",
        "PRECISE ASTRONOMICAL OBSERVATIONS"],
     "Catalogue confirms maker, dated 1065 AH/1654-55 CE, brass and steel, attribution to Mashhad, and the explicit distinction between time-telling and precise astronomical observation at this size."),
    ("566713", "A STRING-POWERED FIGURE", [
        "THE MET/A STRING-POWERED FIGURE", "EGYPT/CIRCA 945-664 BCE", "",
        "PULLING A STRING ONCE RAISED ITS ARMS",
        "ONE ARM IS NOW MISSING",
        "A MECHANICAL FIGURE CARVED FROM BOXWOOD"],
     "Catalogue confirms Egypt, Third Intermediate Period, circa 945-664 BCE, boxwood, missing arm and an axle/string mechanism that raised both arms. Original title describes a nude woman; this paraphrase does not invent an identity or purpose."),
]

# Invented object concepts, not objects in The Met or any actual collection.
# Title | imagined maker/place/date line | detail | closing observation.
MET_FICTION = """
THE UMBRELLA CLOCK|MOSS & FINCH/IMAGINED 1888|ITS HANDS OPEN A TINY CANOPY AT NOON|EVEN A SMALL MACHINE CAN EXPECT RAIN
TEACUP ORRERY|GLASS & BRASS/IMAGINED 1902|SEVEN BEADS CIRCLE AN EMPTY SUGAR CUBE|A SOLAR SYSTEM SIZED FOR A SAUCER
THE NIGHT-TRAIN RING|SILVER/IMAGINED 1911|A HINGED LID HIDES A RAILWAY TIMETABLE|ONE VERY SMALL PLACE TO MISS A TRAIN
WIND-UP MOTH|ENAMEL & STEEL/IMAGINED 1794|ITS WINGS MOVE; THE BODY STAYS STILL|FLIGHT WITHOUT DEPARTURE
THE SILENT BELL|PORCELAIN/IMAGINED 1820|A BELL WITH A SOFT CORK CLAPPER|AN OBJECT FOR ANNOUNCING ALMOST NOTHING
POCKET RAINBOW|PRISM & GILT BRASS/IMAGINED 1867|THE CASE HOLDS A PRISM ABOVE A MIRROR|SUNLIGHT IS THE ONLY MOVING PART
MAP OF AN EMPTY CITY|INK ON VELLUM/IMAGINED 1683|THE STREETS ARE NAMED AFTER TOMORROW'S WEATHER|NOBODY HAS MOVED IN YET
MOON-PHASE SPOON|TIN/IMAGINED 1930|ITS HANDLE HAS A ROTATING BLACK-AND-WHITE DISC|A LUNAR CALENDAR AT BREAKFAST
THE PATIENT PEACOCK|WOOD & WIRE/IMAGINED 1764|ONE FEATHER RISES EACH TIME A DRAWER OPENS|A CABINET THAT KEEPS COUNT
TRAVELING INKWELL|LEATHER & PEWTER/IMAGINED 1846|THREE FOLDING FEET KEEP THE BOTTLE LEVEL|A TINY DESK WITH NOWHERE TO SIT
THE TELEGRAPH FAN|PAPER & BAMBOO/IMAGINED 1891|DOTS AND DASHES FOLLOW THE FOLDS|A MESSAGE THAT DISAPPEARS WHEN CLOSED
PORTRAIT OF A SHADOW|OIL ON PANEL/IMAGINED 1708|ONLY THE SITTER'S SHADOW APPEARS|THE PERSON REMAINS OUTSIDE THE FRAME
GLASSHOUSE IN A BUTTON|GLASS & COPPER/IMAGINED 1919|A MINIATURE FERN SITS UNDER A CLEAR DOME|A GARDEN THAT FITS THROUGH A BUTTONHOLE
THE CLOCKWORK OYSTER|SILVER & STEEL/IMAGINED 1772|THE SHELL OPENS TO REVEAL A PAINTED PEARL|A SPRING DOES THE OYSTER'S WORK
TWO-HANDLED KEY|IRON/IMAGINED 1601|EITHER END TURNS THE SAME SMALL LOCK|A SOLUTION WAITING FOR ITS PROBLEM
THE SEVEN-MINUTE VASE|CERAMIC & SAND/IMAGINED 1815|A SEALED HOURGLASS RUNS INSIDE ITS STEM|FLOWERS WITH A DEADLINE
THERMOMETER FOR A DOLL|GLASS & PAPER/IMAGINED 1907|ITS SCALE READS COOL, COZY, AND QUITE WARM|PRECISION WAS NOT THE POINT
THE AUTUMN COMB|CARVED HORN/IMAGINED 1789|EACH TOOTH ENDS IN A DIFFERENT LEAF SHAPE|A SMALL FOREST FOR YOUR POCKET
SNUFFBOX OF THE TIDES|ENAMEL & BRASS/IMAGINED 1836|A PAINTED SEA RISES WHEN THE LID LIFTS|HIGH TIDE ON DEMAND
THE FOLDING STAIRCASE|WOOD/IMAGINED 1655|THIRTEEN TINY STEPS PACK INTO A SQUARE|AN ARCHITECTURAL MODEL OF GOING UP
INSTRUMENT FOR LOST MINUTES|BRASS & IVORY-COLOR RESIN/IMAGINED 2020|ALL SIX DIALS POINT TO A DIFFERENT NOW|THE TITLE PROMISES MORE THAN IT DELIVERS
""".strip()

# Fictional prior-year anniversaries. None is a claim about scientific history.
# Year | headline | imagined event | original narrative detail.
SCIENCE_FICTION = """
1831|A CLOUD IN A BELL JAR|A FICTIONAL LAB BUILDS A HAND-CRANKED CLOUD MODEL|THE NOTEBOOK CALLS THE RESULT MOSTLY FOG
1876|THE LISTENING BRIDGE|INVENTOR MIRA VALE TESTS A BRIDGE WITH TUNING FORKS|ONE NOTE TRAVELS FARTHER THAN HER FOOTSTEPS
1904|A MAP MADE OF ECHOES|THE IMAGINED FEN OBSERVATORY MAPS A ROOM BY SOUND|THE DOORWAY APPEARS AS A GAP IN THE ECHO
1921|COUNTING FALLING LEAVES|A FICTIONAL COUNTER SORTS PAPER LEAVES BY SHAPE|THE OAK SHAPE JAMS THE MACHINE
1958|THE ONE-PIXEL PORTRAIT|A MADE-UP DISPLAY LAB LIGHTS ITS FIRST SQUARE|THE PORTRAIT IS MOSTLY A MATTER OF FAITH
1973|THE CLOCK THAT DRIFTS|A FICTIONAL TEAM COMPARES TWO HOMEMADE CLOCKS|THE DISAGREEMENT BECOMES THE EXPERIMENT
1812|WEIGHING A WHISPER|AN IMAGINED BALANCE RESPONDS TO MOVING AIR|THE HEAVIEST WHISPER BELONGS TO A DRAFT
1899|A POSTCARD FROM THE DEEP|FICTIONAL DIVERS SEND A SIGNAL THROUGH A LONG CABLE|THE MESSAGE SAYS THE LAMP IS STILL ON
1937|THE PAPER WIND TUNNEL|A MADE-UP WORKSHOP TESTS WINGS CUT FROM ENVELOPES|THE STAMPED CORNER FLIES WORST
1965|A ROBOT LEARNS A CORRIDOR|AN IMAGINED CART FINDS ITS WAY BY PAINTED LINES|IT LOSES THE TRAIL UNDER A RUG
1844|THE SUNLIGHT NOTEBOOK|FICTIONAL OBSERVER T. REED LOGS A MOVING SHADOW|THE MARGIN FILLS BEFORE THE SHADOW STOPS
1882|A LENS MADE OF WATER|AN IMAGINED OPTICS CLASS FILLS A CURVED GLASS DISH|THE WORLD TURNS UPSIDE DOWN ON THE DESK
1916|THE TWO-SECOND CAMERA|A FICTIONAL SHUTTER OPENS FOR EXACTLY TWO SECONDS|EVERY PORTRAIT CONTAINS A SMALL GHOST
1949|THE MECHANICAL MAZE|A MADE-UP BRASS MOUSE FOLLOWS A ROW OF SWITCHES|THE CHEESE IS ALSO BRASS
1986|SNOWFLAKES BY TELEPHONE|A FICTIONAL TERMINAL SENDS SIX-POINTED PATTERNS|WINTER ARRIVES ONE CHARACTER AT A TIME
1827|THE MAGNETIC GARDEN|AN IMAGINED CLASS ARRANGES IRON DUST ON PAPER|THE FLOWERS BLOOM WHEN THE MAGNET MOVES
1863|A TINY SEISMOGRAPH|A FICTIONAL PENDULUM DRAWS THE MOTION OF A TABLE|THE LARGEST EARTHQUAKE IS A SLAMMED DOOR
1909|THE LONGEST WIRE|A MADE-UP SIGNAL TEST RUNS AROUND A SCHOOLYARD|THE REPLY RETURNS BEFORE THE RUNNER DOES
1932|THE INVISIBLE INK CLUB|FICTIONAL STUDENTS COMPARE THREE SECRET INKS|THE BEST MESSAGE IS THE ONE THEY CAN READ BACK
1961|A KITE WITH A NOTEBOOK|AN IMAGINED WEATHER EXPERIMENT LIFTS PAPER ALOFT|THE LANDING RECORDS MORE THAN THE FLIGHT
1994|THE SLOWEST COMPUTER|A FICTIONAL MACHINE ADDS WITH FALLING MARBLES|A CARRY TAKES THE SCENIC ROUTE
1806|THE WATER CLOCK RACE|AN IMAGINED CLASS TIMES THREE LEAKING BOWLS|THE WINNER HAS THE SMALLEST HOLE
1855|A RAINBOW ON THE WALL|FICTIONAL OPTICIAN ELLIS QUILL ROTATES A PRISM|THE COLOR BAND CROSSES THE WHOLE WORKSHOP
1893|THE TALKING TUBE TEST|A MADE-UP STATION SENDS WORDS THROUGH A PIPE|THE TURN IN THE PIPE SWALLOWS EVERY S
1928|A SCALE FOR DEWDROPS|AN IMAGINED BALANCE WEIGHS WATER ON A LEAF|THE DROP FALLS BEFORE THE SECOND READING
1951|THE ELECTRIC HERBARIUM|A FICTIONAL CABINET USES LAMPS TO INDEX LEAVES|PRESS FERN: THE RIGHT DRAWER GLOWS
1978|A POCKET PLANETARIUM|A MADE-UP STAR PROJECTOR FITS IN A LUNCH TIN|THE HANDLE CASTS ITS OWN CONSTELLATION
1839|THE QUIETEST GEAR|FICTIONAL MAKERS COMPARE WOOD, METAL, AND CORK|THE CORK GEAR IS QUIET UNTIL IT BREAKS
1913|A MAP OF WARM WINDOWS|AN IMAGINED OBSERVER PLOTS TEMPERATURE BY HAND|THE BAKERY IS THE BRIGHTEST SQUARE
2001|THE LAST EMPTY CELL|A FICTIONAL DISPLAY TEST FILLS 132 SMALL TILES|ONE BLANK MAKES THE MESSAGE READABLE
""".strip()

# These are imagined 1926 vignettes, not invented claims about named real people.
CENTURY_FICTION = """
A PLATFORM FOR TOMORROW|THE FICTIONAL TOWN OF BRAMBLE OPENS A MODEL STATION|NO TRACKS YET, BUT THE CLOCK IS READY
RADIO AT THE TEA SHOP|AN IMAGINED CAFE ADDS A LOUDSPEAKER ABOVE THE KETTLE|THE FIRST LISTENER REQUESTS LESS STATIC
THE ELECTRIC UMBRELLA|A MADE-UP EXHIBITION UNVEILS A LIGHT-UP CANOPY|RAIN IS OPTIONAL; BATTERIES ARE NOT
A LETTER BY PNEUMATIC POST|FICTIONAL CLERKS SEND A NOTE THROUGH A GLASS TUBE|IT REACHES THE NEXT DESK WITH A THUMP
THE MIDNIGHT AIRSHIP|AN IMAGINED POSTER PROMISES A NIGHT FLIGHT TO THE SEA|THE TICKET IS LARGER THAN THE LUGGAGE LABEL
LUNCH FROM A MACHINE|A FICTIONAL AUTOMAT SERVES PIE BEHIND TINY DOORS|THE LAST SLICE HAS ITS OWN WINDOW
THE PORTABLE PICTURE HOUSE|A MADE-UP SHOWMAN PACKS A PROJECTOR INTO TWO CASES|THE CINEMA ARRIVES BEFORE THE CHAIRS
A TRAFFIC SIGNAL FOR BOATS|AN IMAGINED CANAL TRIES RED AND GREEN LAMPS|THE DUCKS REMAIN UNIMPRESSED
THE HOUSE OF SWITCHES|A FICTIONAL DISPLAY HOME HAS A BUTTON IN EVERY ROOM|ONE OF THEM ONLY RINGS A BELL
THE SILENT TYPEWRITER|A MADE-UP WORKSHOP WRAPS ITS MACHINE IN FELT|NOW THE RETURN BELL SEEMS VERY LOUD
THE ROOFTOP WEATHER BUREAU|FICTIONAL PUPILS POST A FORECAST ABOVE THEIR SCHOOL|THE CHALK IS NOT WATERPROOF
A MOTORCAR FOR THE POSTMAN|AN IMAGINED VILLAGE REPLACES ONE BICYCLE WITH A VAN|THE POSTMAN MISSES THE SHORTCUT
THE WIRELESS DANCE|A FICTIONAL HALL RECEIVES MUSIC FROM ANOTHER TOWN|THE BAND TAKES A BREAK WITHOUT KNOWING
A NEW KIND OF TICKET|AN IMAGINED TRAM PRINTS ITS FARES ON NARROW ROLLS|ONE TICKET IS LONGER THAN THE JOURNEY
THE MECHANICAL SHOP WINDOW|A MADE-UP TOY TRAIN CIRCLES A DISPLAY OF HATS|EVERY STOP IS MILLINERY
BREAKFAST OF THE FUTURE|A FICTIONAL EXHIBIT TIMES TOAST WITH A SMALL MOTOR|THE FUTURE SMELLS SLIGHTLY BURNT
A TELEPHONE IN THE LIFT|AN IMAGINED HOTEL INSTALLS A WALL TELEPHONE|THE CONVERSATION RISES THREE FLOORS
THE FOLD-AWAY KITCHEN|A FICTIONAL CATALOG OFFERS A KITCHEN IN A CUPBOARD|THE SALESMAN COOKS WITH THE DOORS OPEN
NEWS ON A MOVING SIGN|AN IMAGINED SHOP TESTS A ROW OF CHANGING LETTERS|THE CROWD WAITS FOR THE FULL SENTENCE
THE GLASS RAILWAY MAP|A MADE-UP STATION LIGHTS EACH STOP FROM BEHIND|THE NEXT TRAIN IS STILL LATE
A CAMERA FOR THE BICYCLE|A FICTIONAL BRACKET PUTS A CAMERA ON THE HANDLEBAR|THE FIRST ALBUM CONTAINS MANY LAMPPOSTS
THE AUTOMATIC PAGE TURNER|AN IMAGINED MUSIC STAND USES A FOOT PEDAL|THE PIANIST LOSES A PAGE AND FINDS A RHYTHM
A SUITCASE OF RECORDS|A FICTIONAL PORTABLE PLAYER ARRIVES IN ITS OWN CASE|THE PICNIC NOW NEEDS A NEEDLE
THE VACUUM POSTBOX|AN IMAGINED OFFICE SUCKS ENVELOPES INTO THE BASEMENT|THE SORTER REQUESTS A WARNING BELL
A NIGHT MAP OF THE CITY|A MADE-UP EXHIBIT MARKS STREETLIGHTS WITH GOLD DOTS|THE RIVER IS THE ONLY DARK ROAD
THE CLOCK IN EVERY ROOM|A FICTIONAL HOUSE CONNECTS SIX CLOCKS TO ONE MOTOR|ONE POWER CUT MAKES THEM ALL AGREE
A WINDOW THAT CHANGES COLOR|AN IMAGINED THEATER TRIES ROTATING GLASS PANELS|SUNSET CAN NOW HAPPEN TWICE
THE DESK-SIZED AIRPORT|A MADE-UP MODEL SHOWS PLANES MOVED BY HIDDEN WIRES|THE CLOUDS ARE COTTON; THE QUEUE IS REAL
A CHAIR WITH A READING LAMP|A FICTIONAL CATALOG ADDS LIGHT TO THE ARMREST|THE SWITCH IS WHERE YOUR BOOK WANTS TO BE
TOMORROW IN A SHOP WINDOW|AN IMAGINED DISPLAY GATHERS THIRTY SMALL INVENTIONS|SOME FUTURES FIT IN A SINGLE ROOM
""".strip()

# Date-matched factual anchors, verified against institutional primary sources.
# Other dates retain the explicit fictional layout scenarios above.
HISTORY_REAL = {
    "science_history": {
        "10-14": {
            "eventDate": "1947-10-14", "id": "preview-science-1947-yeager",
            "label": "FASTER THAN SOUND",
            "lines": ["SCIENCE / 1947", "CHUCK YEAGER FLIES", "FASTER THAN SOUND",
                      "IN A BELL XS-1", "NACA PLANNED THE TEST"],
            "sources": ["https://www.nasa.gov/image-article/october-14-1947/"],
            "facts": "NASA identifies October 14, 1947, Yeager, the Bell XS-1, supersonic flight, and NACA's flight planning/instrumentation. No exact speed, altitude, or disputed earlier-flight claim is added.",
        },
        "10-15": {
            "eventDate": "1997-10-15", "id": "preview-science-1997-cassini",
            "label": "CASSINI LEAVES FOR SATURN",
            "lines": ["SCIENCE / 1997", "CASSINI-HUYGENS", "LAUNCHES FOR SATURN",
                      "", "NEARLY SEVEN YEARS", "TO REACH SATURN"],
            "sources": ["https://science.nasa.gov/mission/cassini/the-journey/timeline/",
                        "https://science.nasa.gov/mission/cassini/quick-facts/"],
            "facts": "NASA's mission timeline gives October 15, 1997, the Cassini orbiter and Huygens probe, and a nearly seven-year journey. Quick Facts confirms launch and July 1, 2004 UTC arrival. The card describes travel duration, not an immediate arrival.",
        },
        "10-18": {
            "eventDate": "1967-10-18", "id": "preview-science-1967-venera4",
            "label": "93 MINUTES ABOVE VENUS",
            "lines": ["SCIENCE / 1967", "VENERA 4 ENTERS VENUS'", "ATMOSPHERE",
                      "93 MINUTES OF DATA", "THEN SILENCE, STILL", "ABOVE THE SURFACE"],
            "sources": ["https://www.nasa.gov/history/55-years-ago-mariner-5-explores-venus/",
                        "https://science.nasa.gov/deep-space-exploration/"],
            "facts": "NASA's history article confirms the October 18, 1967 entry, 93-minute transmission, and loss of signal above the surface. NASA's chronology confirms the date. This deliberately does not repeat the original erroneous surface-landing claim.",
        },
        "10-24": {
            "eventDate": "1851-10-24", "id": "preview-science-1851-ariel-umbriel",
            "label": "TWO NEW MOONS OF URANUS",
            "lines": ["SCIENCE / 1851", "WILLIAM LASSELL FINDS", "ARIEL & UMBRIEL",
                      "TWO MOONS OF URANUS", "", "BREWING FUNDED HIS", "TELESCOPES"],
            "sources": ["https://science.nasa.gov/uranus/moons/ariel/",
                        "https://science.nasa.gov/uranus/moons/umbriel/"],
            "facts": "Both NASA moon pages give October 24, 1851 and William Lassell. The Ariel page says his brewery-business fortune financed his telescopes. Two discoveries share the exact date; no observational hour or location is asserted.",
        },
    },
    "century_history": {
        "10-14": {
            "eventDate": "1926-10-14", "id": "preview-century-1926-pooh",
            "label": "WINNIE-THE-POOH IS PUBLISHED",
            "lines": ["A CENTURY AGO / 1926", "WINNIE-THE-POOH", "REACHES BOOKSHOPS",
                      "A.A. MILNE'S STORIES", "E.H. SHEPARD'S DRAWINGS"],
            "sources": ["https://www.hayfestival.com/news/blog.aspx?post=1812",
                        "https://my.surrey.ac.uk/events/2026-10-14-winnie-pooh-archive-visit",
                        "https://old-digitalcollections.nypl.org/items/e15bff60-426c-013f-7154-0242ac110003"],
            "facts": "Hay Festival's announcement with publisher Farshore explicitly dates first publication to October 14, 1926. The University of Surrey's Shepard archive independently marks the exact centenary. NYPL's physical-book catalogue verifies the author and illustrator. Publication of the book is distinguished from the character's earlier appearances.",
        },
        "10-31": {
            "eventDate": "1926-10-31", "id": "preview-century-1926-houdini",
            "label": "HOUDINI'S LAST HALLOWEEN",
            "lines": ["A CENTURY AGO / 1926", "HARRY HOUDINI DIES", "ON HALLOWEEN, AGED 52",
                      "", "THE ESCAPE ARTIST ALSO", "EXPOSED FAKE MEDIUMS"],
            "sources": ["https://www.loc.gov/resource/varshoud.hs051/",
                        "https://www.loc.gov/item/today-in-history/june-22/"],
            "facts": "Library of Congress catalogue metadata for contemporary obituary clippings gives October 31, 1926. Its historical essay verifies age 52 and his work exposing fraudulent mediums. The card avoids the simplified punch/appendicitis causal story and adds no supernatural claim.",
        },
        "11-11": {
            "eventDate": "1926-11-11", "id": "preview-century-1926-numbered-roads",
            "label": "ROADS GET A COMMON NUMBERING PLAN",
            "lines": ["A CENTURY AGO / 1926", "U.S. HIGHWAY NUMBERS", "WIN APPROVAL",
                      "", "ONE ROUTE NUMBER", "ACROSS STATE LINES"],
            "sources": ["https://www.fhwa.dot.gov/candc/timeline.cfm",
                        "https://www.fhwa.dot.gov/infrastructure/not4f.cfm"],
            "facts": "FHWA dates AASHO approval of the U.S. numbered-highway plan to November 11, 1926, followed by implementation by the states. Its historical chapter explains the continuous-number purpose. The card describes approval of a numbering system, not construction or opening of every road that day.",
        },
    },
}


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n")


def record(kind, item_id, lines, *, sources=None, verification=FICTION, event=None, emphasis=None):
    result = {
        "id": item_id, "kind": kind, "lines": lines, "eventDate": event,
        "sourceUrls": sources or [f"https://example.invalid/fixtures/{kind}/{item_id}"],
        "verification": verification,
        "reuse": ("Original fictional layout-test prose. Not an actual object or historical event. "
                  "Do not admit this fixture to production content." if verification == FICTION else
                  "Original concise display paraphrases of source facts. No images, audio, dictionary examples, or catalogue prose reproduced."),
        "ready": True,
    }
    if emphasis:
        result["emphasis"] = emphasis
    return result


def case(index, item, label, provenance, note):
    date = START + dt.timedelta(days=index)
    return {
        "date": date.isoformat(), "now": date.isoformat() + "T16:00:00Z",
        "label": label, "provenance": provenance, "note": note,
        "input": {"version": 1, "records": [item]}, "expected": "card",
    }


def build_words():
    records = [copy.deepcopy(r) for r in SEED if r["kind"] == "word_of_day"]
    evidence = []
    for raw in WORD_DATA.splitlines():
        word, part, gloss, hook = raw.split("|")
        url = f"https://www.merriam-webster.com/dictionary/{word}"
        lines = [f"WORD OF THE DAY/{part}", f"✨ {word.upper()} ✨", "", gloss]
        if hook:
            lines += ["", hook]
        verification = (f"Checked {CHECKED} against the official Merriam-Webster entry. "
                        "The selected sense and any word-history note are original concise paraphrases; "
                        "this card is not an exhaustive dictionary entry.")
        records.append(record("word_of_day", f"preview-word-{word}", lines,
                              sources=[url], verification=verification, emphasis=word.upper()))
        evidence.append({"word": word, "partOfSpeech": part, "sourceUrl": url,
                         "checked": CHECKED, "method": "Official dictionary page read through browser search tool",
                         "selectedSenseParaphrase": gloss, "historyParaphrase": hook or None})
    cases = []
    for i, item in enumerate(records):
        baseline = i < 4
        cases.append(case(i, item, item["emphasis"],
            "Unchanged content/seed.json baseline; prior verification retained." if baseline else
            f"Real word; official Merriam-Webster entry checked {CHECKED}. Original display paraphrase.",
            "Baseline copy is unchanged, including its length and pagination pressure." if baseline else
            "Synthetic preview date, not the dictionary publisher's official word-of-the-day schedule. "
            + ("Short definition-only variant." if len(item["lines"]) == 4 else "Definition plus a sourced word-history hook.")))
    write_json(FIXTURES / "word_of_day/cases.json", cases)
    write_json(FIXTURES / "word_of_day/evidence.json", evidence)


def build_met():
    records = [copy.deepcopy(r) for r in SEED if r["kind"] == "met_object"]
    evidence = []
    for object_id, title, lines, checked in MET_REAL:
        url = f"https://www.metmuseum.org/art/collection/search/{object_id}"
        records.append(record("met_object", f"preview-met-{object_id}", lines,
            sources=[url, "https://www.metmuseum.org/hubs/open-access"],
            verification=f"Checked {CHECKED} against The Met official object page. {checked}"))
        evidence.append({"objectId": object_id, "sourceUrl": url, "checked": CHECKED,
                         "method": "Official catalogue page read through browser search tool",
                         "factsParaphrased": checked, "displayTitle": title})
    for i, raw in enumerate(MET_FICTION.splitlines()):
        title, origin, detail, hook = raw.split("|")
        records.append(record("met_object", f"preview-fiction-object-{i + 1:02}",
            ["FICTIONAL FIXTURE", title, origin, "", detail, hook]))
    cases = []
    for i, item in enumerate(records):
        fiction = item["verification"] == FICTION
        label = item["lines"][1] if fiction else item["lines"][0].removeprefix("THE MET/")
        cases.append(case(i, item, label,
            FICTION + "; an invented object, not part of The Met collection." if fiction else
            "Unchanged content/seed.json baseline; prior verification retained." if i < 3 else
            f"Real Met collection object; official catalogue checked {CHECKED}.",
            "Synthetic editorial input for the existing curated adapter. Fixture status is visible on the board. "
            "No fictional claim is attached to a real Met object." if fiction else
            "Baseline copy is unchanged." if i < 3 else
            "Original catalogue paraphrase. Uncertain dates, attribution, and missing components stay qualified."))
    write_json(FIXTURES / "met_object/cases.json", cases)
    write_json(FIXTURES / "met_object/evidence.json", {
        "apiProbe": {"date": CHECKED, "url": "https://collectionapi.metmuseum.org/public/collection/v1/search?hasImages=true&q=clock",
                     "result": "HTTP 410; no API payload saved or represented as current adapter input."},
        "officialCatalogueEvidence": evidence,
        "syntheticRecords": len(MET_FICTION.splitlines()),
    })


def build_history(kind, raw_data):
    cases = []
    evidence = []
    for i, raw in enumerate(raw_data.splitlines()):
        date = START + dt.timedelta(days=i)
        real = HISTORY_REAL[kind].get(date.strftime("%m-%d"))
        if real:
            item = record(kind, real["id"], real["lines"], sources=real["sources"],
                verification=f"Checked {CHECKED} against the linked institutional sources. {real['facts']}",
                event=real["eventDate"])
            cases.append(case(i, item, real["label"],
                f"Real historical anniversary; exact date and display facts checked {CHECKED} against linked institutional sources.",
                "Original factual display paraphrase in the current curated Pack schema. "
                "This isolated preview record has not been installed in production."))
            evidence.append({"itemId": real["id"], "eventDate": real["eventDate"],
                "sourceUrls": real["sources"], "checked": CHECKED,
                "method": "Institutional source pages read through browser search tool",
                "factsParaphrased": real["facts"]})
            continue
        if kind == "science_history":
            year, title, event, hook = raw.split("|")
            header = f"SCIENCE / {year}"
        else:
            title, event, hook = raw.split("|")
            year, header = "1926", "A CENTURY AGO / 1926"
        item = record(kind, f"preview-fiction-{kind}-{i + 1:02}",
            ["FICTIONAL FIXTURE", header, title, "", event, hook],
            event=f"{year}-{date.month:02}-{date.day:02}")
        cases.append(case(i, item, title, FICTION,
            "Invented event and exact anniversary date, created only to exercise the current curated-pack adapter. "
            "This is a layout/editorial scenario, not a researched historical anniversary. "
            "ready=true exists only to pass fixture admission and must not be copied into production."))
    write_json(FIXTURES / kind / "cases.json", cases)
    write_json(FIXTURES / kind / "evidence.json", evidence)


def verify():
    """Check corpus shape; the Rust preview harness checks real Pack/fit behavior."""
    channels = ["word_of_day", "met_object", "science_history", "century_history"]
    seen = set()
    for kind in channels:
        cases = json.loads((FIXTURES / kind / "cases.json").read_text())
        assert len(cases) == 30, (kind, len(cases))
        for i, value in enumerate(cases):
            date = START + dt.timedelta(days=i)
            assert value["date"] == date.isoformat()
            assert value["now"] == date.isoformat() + "T16:00:00Z"
            assert value["expected"] == "card"
            item = value["input"]["records"][0]
            assert item["kind"] == kind
            assert item["id"] not in seen
            seen.add(item["id"])
            assert 1 <= len(item["lines"]) <= 8
            assert all(len(line) <= 56 and not any(c in line for c in "\n\r\t") for line in item["lines"]), item["id"]
            assert item["ready"] and item["sourceUrls"]
            if item["verification"] == FICTION:
                assert item["lines"][0] == "FICTIONAL FIXTURE"
                assert all(url.startswith("https://example.invalid/fixtures/") for url in item["sourceUrls"])
            if kind.endswith("history"):
                event = dt.date.fromisoformat(item["eventDate"])
                assert (event.month, event.day) == (date.month, date.day)
                assert event.year == 1926 if kind == "century_history" else event.year < 2026
        if kind in ("word_of_day", "met_object"):
            baseline = [r for r in SEED if r["kind"] == kind]
            assert [c["input"]["records"][0] for c in cases[:len(baseline)]] == baseline
    fiction_count = sum(c["input"]["records"][0]["verification"] == FICTION
        for kind in channels for c in json.loads((FIXTURES / kind / "cases.json").read_text()))
    assert fiction_count == 74
    assert len(HISTORY_REAL["science_history"]) == 4
    assert len(HISTORY_REAL["century_history"]) == 3
    print(f"PASS: 120 dated curated cases; seven unchanged baselines; seven real history anchors; {fiction_count} visibly fictional records; all source rows within 8x56.")


if __name__ == "__main__":
    build_words()
    build_met()
    build_history("science_history", SCIENCE_FICTION)
    build_history("century_history", CENTURY_FICTION)
    verify()
