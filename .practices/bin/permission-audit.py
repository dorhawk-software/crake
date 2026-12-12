#!/usr/bin/env python3
"""check-permission-words' reading half: a button that leads to a system
permission prompt says Continue or Next, never "Allow" (mobile/app-review.md).

    permission-audit.py [--verbs REGEX] [--nouns REGEX] FILE...

Reads the strings people see the way check-voice does (voice-audit.py,
beside this file): string literals in code, values in JSON, .strings,
.arb, .po, Android strings.xml. A string catalog (.xcstrings) is read
whole: its keys are the source language's copy, and each translation is
read too. An entry Xcode marked stale ("extractionState": "stale") is
skipped: no code uses it, so no screen shows it. An entry that isn't
marked stale counts, used or not: it ships in the app.

Two findings:
  - a button-like string (the whole string) that is a "grant" verb and a
    permission: "Allow notifications", "Povolit Čas u obrazovky",
    "Permitir acceso a tus fotos", "Turn on location";
  - in a code file that asks for a permission (requestAuthorization,
    requestAccess, PermissionsAndroid.request...), a bare "Allow",
    "Enable", "Povolit", "Permitir".

And the primer (ui/visual-craft.md, "A screen says what it is about"):
  - a view that asks for a permission (a SwiftUI or UIKit view, a Compose
    function, a React component, a Flutter widget, whose code calls one of
    the requests above) names that permission in its own copy, in every
    language the string catalogs ship: "notifications", "upozornění",
    "notificaciones". Which permission is read from the call's line (the
    receiver, UNUserNotificationCenter, AVCaptureDevice ... .video), else
    from the file (its imports); a request no word gives away takes any
    permission's noun. A string in the catalog counts in each language it
    is translated to, and its source text in the rest, as iOS shows it.
    A file that asks with no view in it (a model) isn't read; every run
    says how many. A request only a debug build compiles (#if DEBUG) is
    left out.

    permission-audit.py [--verbs REGEX] [--nouns REGEX] [--catalog FILE]... FILE...

--catalog names the string catalogs (.xcstrings) the copy is translated
in, read even when only a view is checked.

Exit 0 clean, 1 findings, 2 a file it couldn't read.
Why: App Review refused an iPhone app on 16 Nov 2026 (Guideline 5.1.1(iv))
for an "ALLOW SCREEN TIME ACCESS" button before the Screen Time prompt.
On 8 Dec 2026 a tester needed half a minute to see that an onboarding
screen, "Only when it counts", asked for notifications: the word was on
no line of it, in English, Czech or Spanish.
"""
import importlib.util
import json
import os
import re
import sys

sys.dont_write_bytecode = True  # no __pycache__ in the project's .practices/bin
here = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("voice_audit", os.path.join(here, "voice-audit.py"))
voice = importlib.util.module_from_spec(spec)
spec.loader.exec_module(voice)

# Per language: the verbs that ask for a permission, and what they ask for.
# The words are matched as the whole string (a button), any case.
LANGS = {
    "en": (
        r"allow|grant|enable|turn on|give|permit|authori[sz]e",
        r"(?:push )?notifications?|alerts|location(?: services)?|camera|microphone|mic|photos?|photo library"
        r"|contacts|tracking|bluetooth|health(?: data)?|screen time|calendars?|reminders|motion(?: (?:&|and) fitness)?"
        r"|speech recognition|face id|local network|media library|music|home(?: data)?",
        r"access|permissions?",
    ),
    "cs": (
        r"povol(?:it|te|)|uděl(?:it|te)|zapn(?:out|ěte|i)|d(?:át|ejte)|umožn(?:it|ěte)|poskytn(?:out|ěte)",
        r"oznámení|upozornění|notifikac\w*|poloh\w*|kamer\w*|fotoaparát\w*|mikrofon\w*|fotk\w*|fotografi\w*"
        r"|kontakt\w*|sledování|bluetooth|zdrav\w*|čas\w* u obrazovky|kalendář\w*|připomín\w*|face id",
        r"přístup\w*|oprávnění",
    ),
    "es": (
        r"permit(?:ir|e|a)|habilit(?:ar|a|e)|activ(?:ar|a|e)|conced(?:er|e|a)|otorg(?:ar|a|ue)|dar|da|autoriz(?:ar|a|e)",
        r"(?:las |los |la |el |tus |tu )?(?:notificaciones|alertas|ubicación|cámara|micrófono|fotos|contactos|rastreo"
        r"|seguimiento|bluetooth|salud|tiempo en pantalla|calendarios?|recordatorios|face id)",
        r"(?:el )?acceso|(?:los )?permisos?",
    ),
    "vi": (
        r"cho phép|bật|cấp(?: quyền)?",
        r"thông báo|vị trí|máy ảnh|camera|micrô|ảnh|danh bạ|theo dõi|bluetooth|sức khỏe|thời gian sử dụng|lịch",
        r"(?:quyền )?truy cập|quyền",
    ),
}

# A file that asks the OS for a permission: its bare "Allow" is the button before the prompt.
ASKS = re.compile(
    r"\b(?:requestAuthorization|requestAccess|requestWhenInUseAuthorization|requestAlwaysAuthorization"
    r"|requestTrackingAuthorization|requestFullAccessTo\w+|requestWriteOnlyAccessTo\w+|requestRecordPermission"
    r"|requestPermissions?|requestPermissionsAsync|PermissionsAndroid\.request\w*|RequestPermission|requestNotifications"
    r"|requestMultiple|launchPermissionRequest)\b")

# Each permission: what in the code asks for it, and the nouns that name it, per language. A view
# that asks names its permission in every language the catalogs ship (ui/visual-craft.md).
PERMISSIONS = {
    "notifications": (
        r"UNUserNotificationCenter|UserNotifications|requestNotifications|POST_NOTIFICATIONS|registerForRemoteNotifications"
        r"|Notif\w*\s*\.\s*request\w*|messaging\(\)\s*\.\s*requestPermission",
        {"en": r"notifications?|notify|notified|push(?:es)?|alerts?", "cs": r"upozorn\w*|oznámen\w*|notifikac\w*",
         "es": r"notificaci\w*|notific\w*|avisos?|avisar\w*|alertas?", "vi": r"thông báo"}),
    "Screen Time": (
        r"AuthorizationCenter|FamilyControls|DeviceActivity|ManagedSettings",
        {"en": r"screen time", "cs": r"čas\w* u obrazovky|čas\w* před obrazovkou", "es": r"tiempo (?:en|de|frente a la) pantalla|tiempo de uso",
         "vi": r"thời gian sử dụng"}),
    "location": (
        r"CLLocationManager|CoreLocation|requestWhenInUseAuthorization|requestAlwaysAuthorization|ACCESS_(?:FINE|COARSE|BACKGROUND)_LOCATION"
        r"|Location\s*\.\s*request\w*|geolocation",
        {"en": r"location|where you are", "cs": r"poloh\w*", "es": r"ubicaci\w*|localizaci\w*", "vi": r"vị trí"}),
    "the camera": (
        r"AVMediaType\.video|\(for:\s*\.video\)|\bCAMERA\b|Camera\s*\.\s*request\w*|requestCameraPermissions\w*",
        {"en": r"camera", "cs": r"kamer\w*|fotoaparát\w*", "es": r"cámara", "vi": r"máy ảnh|camera"}),
    "the microphone": (
        r"AVMediaType\.audio|\(for:\s*\.audio\)|recordPermission|requestRecordPermission|RECORD_AUDIO|AVAudioApplication"
        r"|Audio\s*\.\s*request\w*",
        {"en": r"microphone|mic", "cs": r"mikrofon\w*", "es": r"micrófono", "vi": r"micrô"}),
    "photos": (
        r"PHPhotoLibrary|\bimport Photos\b|READ_MEDIA_IMAGES|READ_EXTERNAL_STORAGE|MediaLibrary\s*\.\s*request\w*|requestMediaLibraryPermissions\w*",
        {"en": r"photos?|photo library|pictures?", "cs": r"fotk\w*|fotografi\w*|obrázk\w*", "es": r"fotos?|fotografías?|imágenes",
         "vi": r"ảnh"}),
    "contacts": (
        r"CNContactStore|\bimport Contacts\b|READ_CONTACTS|Contacts\s*\.\s*request\w*",
        {"en": r"contacts?", "cs": r"kontakt\w*", "es": r"contactos?", "vi": r"danh bạ"}),
    "tracking": (
        r"ATTrackingManager|AppTrackingTransparency|requestTrackingAuthorization",
        {"en": r"track\w*", "cs": r"sledov\w*", "es": r"rastre\w*|seguimiento", "vi": r"theo dõi"}),
    "health data": (
        r"HKHealthStore|HealthKit",
        {"en": r"health", "cs": r"zdrav\w*", "es": r"salud", "vi": r"sức khỏe"}),
    "the calendar": (
        r"EKEventStore|EventKit|requestFullAccessTo\w+|requestWriteOnlyAccessTo\w+|READ_CALENDAR|Calendar\s*\.\s*request\w*",
        {"en": r"calendars?|events?|reminders?", "cs": r"kalendář\w*|událost\w*|připomín\w*", "es": r"calendarios?|eventos?|recordatorios?",
         "vi": r"lịch"}),
    "Bluetooth": (
        r"CBCentralManager|CBPeripheralManager|CoreBluetooth|BLUETOOTH_\w+",
        {"en": r"bluetooth", "cs": r"bluetooth\w*", "es": r"bluetooth", "vi": r"bluetooth"}),
    "speech recognition": (
        r"SFSpeechRecognizer|\bimport Speech\b",
        {"en": r"speech|dictation|voice", "cs": r"řeč\w*|diktován\w*|hlas\w*", "es": r"voz|dictado|habla", "vi": r"giọng nói"}),
    "motion": (
        r"CMMotionActivityManager|CMPedometer|CoreMotion|ACTIVITY_RECOGNITION",
        {"en": r"motion|fitness|steps|activity", "cs": r"pohyb\w*|krok\w*|aktivit\w*", "es": r"movimiento|actividad|pasos",
         "vi": r"chuyển động"}),
}
LANG_NAMES = {"en": "English", "cs": "Czech", "es": "Spanish", "vi": "Vietnamese"}
# A view: the file draws a screen, so the request is the primer's button. A model that asks is not read.
VIEW = re.compile(r"\bsome\s+View\b|:\s*(?:\w+\s*,\s*)*View\b|\bUIViewController\b|\bNSViewController\b|@Composable"
                  r"|\bsetContent\s*\{|\breturn\s*\(?\s*<[A-Za-z]|\bWidget\s+build\b")
DECLARED = re.compile(r"\b(?:func|fun|function|def|void|Future<\w*>|async)\s+$")
PLACEHOLDER = re.compile(r"\\\([^()]*(?:\([^()]*\)[^()]*)*\)|%(?:\d+\$)?(?:ll|l|h)?[@dDiuUfsc]|\{[^{}]*\}|\$\{[^{}]*\}")
ALLOW = re.compile(r"practices-allow\s+permission\s*:\s*(.*)")
TAIL = r"\s*(?:[.!…]|\.\.\.)?"


def patterns(extra_verbs, extra_nouns):
    whole, bare = [], []
    for code, (verbs, nouns, access) in LANGS.items():
        if extra_verbs:
            verbs += "|" + extra_verbs
        if extra_nouns:
            nouns += "|" + extra_nouns
        det = r"(?:(?:the|your|all|my|a|tvoj\w*|váš|vaš\w*|svoj\w*|tu|tus|su|sus)\s+)?"
        one = r"(?:\S+\s+)?"  # one word between: the app's name ("Allow Acme notifications")
        obj = (rf"{det}{one}(?:{nouns})(?:\s+(?:{access}))?"  # notifications, Screen Time access
               rf"|{one}(?:{access})(?:\s+(?:to|k|ke|a|al|vào)\s+.{{1,40}})?"  # access, access to your photos
               rf"|{one}(?:to|para)\s+(?:send|use|access|read|see|enviar|usar|acceder a)\s+{det}(?:{nouns})")
        whole.append((code, re.compile(rf"(?:{verbs})\s+(?:{obj}){TAIL}", re.I)))
        bare.append(re.compile(rf"(?:{verbs})(?:\s+(?:it|now|all|access|ahora|vše|nyní))?{TAIL}", re.I))
    return whole, bare


def norm(s):
    s = re.sub(r"\{[^{}]*\}|%\d*\$?[@sdif]|\\\(.*?\)", "X", s)  # placeholders are one word
    return " ".join(s.replace(" ", " ").split())


def catalog(text, path):
    """An .xcstrings file: (line, string, lang, allow-or-None) for each key and translation, and the stale count."""
    data = json.loads(text)
    source = data.get("sourceLanguage", "en")
    out, stale = [], 0

    def values(v):
        if isinstance(v, dict):
            unit = v.get("stringUnit")
            if isinstance(unit, dict) and isinstance(unit.get("value"), str):
                yield unit["value"]
            for k, x in v.items():
                if k != "stringUnit":
                    yield from values(x)
        elif isinstance(v, list):
            for x in v:
                yield from values(x)

    for key, entry in data.get("strings", {}).items():
        entry = entry or {}
        if entry.get("extractionState") == "stale":
            stale += 1
            continue
        at = text.find(json.dumps(key, ensure_ascii=False))
        line = voice.line_at(text, at) if at >= 0 else 1
        mark = ALLOW.search(entry.get("comment", "") or "")
        allow = mark.group(1).strip() if mark else None
        locs = entry.get("localizations", {}) or {}
        if source not in locs:
            out.append((line, key, source, allow))
        for lang, loc in locs.items():
            for s in values(loc):
                out.append((line, s, lang.split("-")[0].split("_")[0], allow))
    return out, stale


def literals(text, path):
    """(line, raw string) for each string literal outside comments, escapes kept ("\\(n)" stays), less a
    Text's comment: argument (it is for translators, not the screen)."""
    out, i, n = [], 0, len(text)
    quotes = '"' if path.endswith((".swift", ".kt", ".kts", ".java", ".go", ".rs")) else "\"'`"
    while i < n:
        if text.startswith("//", i) or (path.endswith(".py") and text[i] == "#"):
            j = text.find("\n", i)
            i = n if j < 0 else j
        elif text.startswith("/*", i):
            j = text.find("*/", i + 2)
            i = n if j < 0 else j + 2
        elif text[i] in quotes:
            end = '"""' if text.startswith('"""', i) else text[i]
            j = i + len(end)
            while j < n and not text.startswith(end, j) and (len(end) == 3 or text[j] != "\n"):
                j += 2 if text[j] == "\\" else 1
            if not re.search(r"\bcomment:\s*$", text[max(0, i - 20):i]):
                out.append((voice.line_at(text, i), text[i + len(end):j]))
            i = j + len(end)
        else:
            i += 1
    return out


def key(s):
    """A string as a catalog's key and the code's literal both read: placeholders one mark, one kind of apostrophe."""
    return " ".join(PLACEHOLDER.sub("X", s).replace("\u2019", "'").replace('\\"', '"').split())


def catalogs(paths):
    """{key: {lang: [values]}} over the catalogs, the shipped languages (base codes) and the source language."""
    index, langs, source = {}, set(), None
    for path in paths:
        data = json.loads(open(path, encoding="utf-8").read())
        source = source or data.get("sourceLanguage", "en").split("-")[0]
        langs.add(data.get("sourceLanguage", "en").split("-")[0])
        for k, entry in (data.get("strings") or {}).items():
            locs = (entry or {}).get("localizations") or {}
            shown = index.setdefault(key(k), {})
            for lang, loc in locs.items():
                base = lang.split("-")[0].split("_")[0]
                langs.add(base)
                shown.setdefault(base, []).extend(voice.catalog_values(loc))
    return index, sorted(langs, key=lambda x: (x != source, x)), source


def debug_lines(text):
    """The lines only a debug build compiles: Swift's #if DEBUG (its #else is the release's), an
    `if (BuildConfig.DEBUG)` or `if (__DEV__)` line. A request there reaches no one who installs the app."""
    out, stack = set(), []
    for n, line in enumerate(text.split("\n"), 1):
        s = line.strip()
        if s.startswith("#if"):
            stack.append(bool(re.match(r"#if\s+DEBUG\b", s)))
        elif s.startswith("#else") or s.startswith("#elseif"):
            if stack:
                stack[-1] = False
        elif s.startswith("#endif"):
            if stack:
                stack.pop()
        if any(stack) or re.search(r"\bif\s*\(\s*(?:BuildConfig\.DEBUG|__DEV__)\s*\)", s):
            out.add(n)
    return out


def asked(text):
    """(line, [permissions]) for each request call in the file; [] when no word gives the permission away."""
    found, debug = [], debug_lines(text)
    file_wide = [name for name, (signal, _) in PERMISSIONS.items() if re.search(signal, text)]
    for m in ASKS.finditer(text):
        if DECLARED.search(text[max(0, m.start() - 30):m.start()]):
            continue  # the request's own definition, not a call
        ln = voice.line_at(text, m.start())
        if ln in debug:
            continue
        around = "\n".join(text.split("\n")[ln - 1:ln + 1])
        here = [name for name, (signal, _) in PERMISSIONS.items() if re.search(signal, around)]
        found.append((ln, here or file_wide))
    return found


def nouns(names, lang, extra):
    """The words that name any of these permissions in this language, or None when it has none."""
    words = [w for n in names or PERMISSIONS for code, w in PERMISSIONS[n][1].items() if lang in (None, code)]
    if extra:
        words.append(extra)
    return re.compile(r"(?<!\w)(?:" + "|".join(words) + r")(?!\w)", re.I) if words else None


def primer(path, text, shelf, extra):
    """Findings for a view that asks for a permission and names it in no copy of a shipped language."""
    index, langs, source = shelf
    lines = text.split("\n")
    said = [s for _, s in literals(text, path) if re.search(r"[^\W\d_]{2}", s)]
    out = []
    for ln, names in asked(text):
        if any(ALLOW.search(x) for x in lines[max(0, ln - 2):ln]):
            continue
        what = " or ".join(names) if names else "a permission"
        for lang in langs or [None]:
            # What the person reads in this language: the translation, or the source text iOS falls back to.
            shown = []
            for s in said:
                tr = index.get(key(s), {}).get(lang)
                shown += [(x, lang) for x in tr] if tr else [(s, source)]
            words = {lang: nouns(names, lang, extra), source: nouns(names, source, extra)}
            if words[lang] is None:
                out.append((path, ln, f"[{lang}] asks for {what}, and the kit has no {lang} words for it: add them to PERMISSION_NOUNS in .practices/config."))
            elif not any(words[at] and words[at].search(norm(x)) for x, at in shown):
                name = (LANG_NAMES.get(lang, lang) + " ") if lang else ""
                out.append((path, ln, f"{'[' + lang + '] ' if lang else ''}asks for {what}, and no {name}copy in this view names it: say it in the title or the body."))
    return out


def main(argv):
    verbs = extra = None
    shelves = []
    while argv[:1] in (["--verbs"], ["--nouns"], ["--catalog"]):
        if argv[0] == "--verbs":
            verbs = argv[1] or None
        elif argv[0] == "--nouns":
            extra = argv[1] or None
        else:
            shelves.append(argv[1])
        argv = argv[2:]
    whole, bare = patterns(verbs, extra)
    findings, broken, stale_total, primers, outside = [], [], 0, [], 0
    shelves += [p for p in argv if p.endswith(".xcstrings") and p not in shelves]
    try:
        shelf = catalogs(shelves)
    except (OSError, UnicodeDecodeError, ValueError) as e:
        broken.append(f"a string catalog: {e}")
        shelf = ({}, [], None)
    for path in argv:
        try:
            if path.endswith(".xcstrings"):
                text = open(path, encoding="utf-8").read()
                strings, stale = catalog(text, path)
                stale_total += stale
            else:
                text, read = voice.read(path)
                lines = text.split("\n")
                strings = []
                for ln, s, lang in read:
                    marks = [m for m in (ALLOW.search(x) for x in lines[max(0, ln - 2):ln]) if m]
                    allow = re.sub(r"\s*(\*/|-->)\s*$", "", marks[-1].group(1)).strip() if marks else None
                    strings.append((ln, s, lang, allow))
        except (OSError, UnicodeDecodeError, ValueError) as e:
            broken.append(f"{path}: {e}")
            continue
        asks = path.endswith(voice.CODE) and ASKS.search(text)
        if asks and VIEW.search(text):
            primers += primer(path, text, shelf, extra)
        elif asks:
            outside += 1
        for ln, s, lang, allow in strings:
            said = norm(s)
            if not said or len(said) > 80:
                continue
            why = None
            if any(p.fullmatch(said) for _, p in whole):
                why = "asks for a permission with a grant verb"
            elif asks and said[:1].isupper() and any(p.fullmatch(said) for p in bare):
                why = "is a grant verb in a file that asks the OS for a permission"
            if not why:
                continue
            if allow is not None:
                if len(allow.split()) < 3:
                    findings.append((path, ln, f"marks an exception without its reason (\"practices-allow permission: {allow}\"): say why in three words or more."))
                continue
            findings.append((path, ln, f"{'[' + lang + '] ' if lang else ''}\"{said}\" {why}."))
    if broken:
        print("check-permission-words could not read these, so it can't say they are clean:")
        for b in broken:
            print(f"  - {b}")
    if findings:
        n = len(findings)
        print(f"\n[permission] {n} finding{'s' if n > 1 else ''}. Rule: A button that leads to a permission prompt says Continue (.practices/docs/mobile/app-review.md).")
        print("  Fix: the button says \"Continue\" or \"Next\" (\"Pokračovat\", \"Continuar\", \"Tiếp tục\"); the line above it says why the app needs the permission. A catalog entry no code uses: delete it.")
        print("  Not the button before a prompt (a step in a guide, a setting's name)? Mark it on its line or the line above, or in the catalog entry's comment: practices-allow permission: <the reason>.")
        print("  Why: App Review refuses \"Allow …\" before the system's own prompt (Guideline 5.1.1(iv)): only the system's prompt may ask. An iPhone app was refused for it on 16 Nov 2026.")
        for path, ln, msg in findings:
            print(f"  - {path}:{ln} {msg}")
    if primers:
        n = len(primers)
        print(f"\n[primer] {n} finding{'s' if n > 1 else ''}. Rule: A screen says what it is about (.practices/docs/ui/visual-craft.md).")
        print("  Fix: the screen before the system's prompt names the permission in its title or body, in every language the app ships:")
        print("  \"Notifications, only when it counts\", \"Upozornění, jen když na tom záleží\", \"Notificaciones, solo cuando importa\".")
        print("  A view that asks but isn't the primer (the primer is another view, or there is none by design)? Mark the request's line or")
        print("  the one above: practices-allow permission: <the reason>.")
        print("  Why: on 8 Dec 2026 a tester needed half a minute to see that \"Only when it counts\" asked for notifications.")
        for path, ln, msg in primers:
            print(f"  - {path}:{ln} {msg}")
    stale_note = f" ({stale_total} stale catalog entr{'ies' if stale_total != 1 else 'y'} skipped)" if stale_total else ""
    outside_note = f"; {outside} file{'s' if outside != 1 else ''} ask{'s' if outside == 1 else ''} with no view in {'it' if outside == 1 else 'them'}, so no primer was read there" if outside else ""
    total = len(findings) + len(primers)
    print(f"\ncheck-permission-words: {len(argv)} file{'s' if len(argv) != 1 else ''}: {total or 'no'} finding{'s' if total != 1 else ''}{stale_note}{outside_note}.")
    return 2 if broken else 1 if total else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
