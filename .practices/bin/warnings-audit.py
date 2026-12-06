"""check-warnings' reading: in each stack the project holds, a warning fails
the build or the gate (common/gates.md, "A rule is an error, or it's off
with a reason"). Read from the project's own settings, with no build.

  warnings-audit.py ROOT FILE...   # the files git holds that set it up

- Rust: the workspace's Cargo.toml denies `warnings` ([workspace.lints.rust],
  or [lints.rust] in a lone package) and every member's Cargo.toml says
  `[lints] workspace = true`.
- JavaScript and TypeScript: every package.json script that runs ESLint
  (eslint, next lint, expo lint) passes --max-warnings 0; with an ESLint
  config, a script the gate runs (NPM_CHECKS) runs ESLint.
- Xcode: every target, in every configuration, builds Swift with warnings as
  errors (SWIFT_TREAT_WARNINGS_AS_ERRORS = YES, or -warnings-as-errors in
  OTHER_SWIFT_FLAGS, through each level that inherits).
- A Swift package: its Package.swift turns warnings into errors
  (.treatAllWarnings(as: .error), or -warnings-as-errors in unsafeFlags).
- Kotlin: a Gradle file sets allWarningsAsErrors to true, and none to false.
WARNINGS_OFF="<stack>: <reason>; ..." leaves a stack (rust, js, xcode,
swiftpm, kotlin) out, with its reason.
"""
import importlib.util
import json
import os
import re
import sys

try:
    import tomllib  # Python 3.11
except ImportError:
    tomllib = None

sys.dont_write_bytecode = True  # importing xcode-audit.py leaves no __pycache__ in the project (common/scratch.md)
HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("xcode_audit", os.path.join(HERE, "xcode-audit.py"))
xcode = importlib.util.module_from_spec(spec)
spec.loader.exec_module(xcode)


def toml(path):
    if tomllib is None:
        raise RuntimeError("reading Cargo.toml needs Python 3.11 or later")
    with open(path, "rb") as fh:
        return tomllib.load(fh)


def denied(table):
    return (table or {}).get("rust", {}).get("warnings") in ("deny", "forbid") or \
        (isinstance((table or {}).get("rust", {}).get("warnings"), dict) and table["rust"]["warnings"].get("level") in ("deny", "forbid"))


def rust(root, members, findings):
    top = toml(os.path.join(root, "Cargo.toml"))
    fix = 'paste .practices/docs/rust/templates/Cargo-lints.toml (warnings = "deny")'
    if "workspace" in top:
        if not denied(top["workspace"].get("lints")):
            findings.append(("rust", "Cargo.toml", f"[workspace.lints.rust] doesn't deny warnings, so a warning passes the build. Fix: {fix} into it."))
        for m in members:
            lints = toml(m).get("lints", {})
            if lints.get("workspace") is not True and not denied(lints):
                findings.append(("rust", os.path.relpath(m, root), "this crate doesn't take the workspace's lints. Fix: add [lints] workspace = true."))
    elif not denied(top.get("lints")):
        findings.append(("rust", "Cargo.toml", f"[lints.rust] doesn't deny warnings, so a warning passes the build. Fix: {fix} as [lints.rust]."))


# ESLint as a command; "npm run eslint" names a script, read on its own.
ESLINT = re.compile(r"(?<!run )(?<![\w-])(?:eslint|next lint|expo lint)(?![\w.-])")
NO_WARNINGS = re.compile(r"--max-warnings[ =]0\b")


def js(root, package, configs, checks, findings):
    scripts = json.load(open(os.path.join(root, package), encoding="utf-8")).get("scripts", {})
    for name, cmd in scripts.items():
        if ESLINT.search(cmd) and not NO_WARNINGS.search(cmd):
            findings.append(("js", package, f'the script "{name}" runs ESLint without --max-warnings 0, so a rule at "warn" never fails it. Fix: add --max-warnings 0 (and set the rules to "error").'))
    if not configs:
        return
    gate = set(checks)
    for name in checks:  # one level of `npm run X` inside a checked script
        gate.update(re.findall(r"(?:npm run|yarn|pnpm(?: run)?)\s+([\w:-]+)", scripts.get(name, "")))
    if not any(ESLINT.search(scripts.get(n, "")) for n in gate):
        findings.append(("js", package, f"there's an ESLint config ({configs[0]}), and no script the gate runs (NPM_CHECKS: {' '.join(checks) or 'none'}) runs ESLint. Fix: a \"lint\" script, eslint . --max-warnings 0."))


def flags(proj, target, config, key):
    """A list setting through the levels that inherit: target, its xcconfig, project, its xcconfig."""
    out = []
    for c in (proj.configs(target).get(config), proj.configs(proj.project).get(config)):
        if not c:
            continue
        v = c.get("buildSettings", {}).get(key)
        if v is None and c.get("baseConfigurationReference"):
            p = proj.file_path(c["baseConfigurationReference"])
            v = raw_xcconfig(p, key) if p else None
        if v is None:
            continue
        v = " ".join(v) if isinstance(v, list) else v
        out.append(v)
        if "$(inherited)" not in v:
            break
    return " ".join(out)


def raw_xcconfig(path, key):
    try:
        for line in open(path, encoding="utf-8"):
            m = re.match(r"\s*" + re.escape(key) + r"\s*=\s*(.*?)\s*(?://.*)?$", line)
            if m:
                return m.group(1)
    except OSError:
        pass
    return None


def xcodeproj(root, path, findings):
    proj = xcode.Project(os.path.join(root, path))
    for ref in proj.project.get("targets", []):
        t = proj.o[ref]
        if t.get("isa") != "PBXNativeTarget":
            continue
        loose = [c for c in proj.configs(t)
                 if proj.setting(t, c, "SWIFT_TREAT_WARNINGS_AS_ERRORS") != "YES"
                 and "-warnings-as-errors" not in flags(proj, t, c, "OTHER_SWIFT_FLAGS").split()]
        if loose:
            findings.append(("xcode", path, f"target {t.get('name', '?')} ({', '.join(loose)}) builds Swift with warnings that pass. Fix: SWIFT_TREAT_WARNINGS_AS_ERRORS = YES at the project level (or -warnings-as-errors in OTHER_SWIFT_FLAGS; -Wwarning <group> keeps one group a warning, with its reason)."))


def swiftpm(root, path, findings):
    text = open(os.path.join(root, path), encoding="utf-8").read()
    if not re.search(r"treatAllWarnings\(\s*as:\s*\.error", text) and "-warnings-as-errors" not in text:
        findings.append(("swiftpm", path, "the package's targets build with warnings that pass. Fix: swiftSettings: [.treatAllWarnings(as: .error)] on each target (Swift 6.2), or .unsafeFlags([\"-warnings-as-errors\"]) in a local package."))


def kotlin(root, gradle, findings):
    on, off = [], []
    for g in gradle:
        text = open(os.path.join(root, g), encoding="utf-8").read()
        if re.search(r"allWarningsAsErrors(?:\s*=\s*|\.set\(\s*)true", text):
            on.append(g)
        if re.search(r"allWarningsAsErrors(?:\s*=\s*|\.set\(\s*)false", text):
            off.append(g)
    for g in off:
        findings.append(("kotlin", g, "allWarningsAsErrors is false here. Fix: true, and fix the warnings."))
    if not on and not off:
        findings.append(("kotlin", gradle[0], "no Gradle file sets allWarningsAsErrors, so Kotlin's warnings pass. Fix: kotlin { compilerOptions { allWarningsAsErrors = true } }."))


def main(argv):
    root, files = argv[0], argv[1:]
    off = {}
    for part in os.environ.get("WARNINGS_OFF", "").split(";"):
        stack, _, why = part.partition(":")
        if stack.strip():
            off[stack.strip()] = why.strip()
    bad = [s for s, why in off.items() if len(why.split()) < 3 or s not in ("rust", "js", "xcode", "swiftpm", "kotlin")]
    if bad:
        print(f"check-warnings: WARNINGS_OFF leaves out {', '.join(bad)} without a known stack (rust, js, xcode, swiftpm, kotlin) and a reason of three words or more.")
        return 2
    findings = []
    members = json.loads(os.environ.get("CARGO_MEMBERS", "[]"))
    checks = os.environ.get("NPM_CHECKS", "").split()
    eslint = [f for f in files if re.search(r"(^|/)(eslint\.config\.[mc]?[jt]s|\.eslintrc(\.\w+)?)$", f)]
    try:
        if "Cargo.toml" in files:
            rust(root, members, findings)
        if "package.json" in files:
            js(root, "package.json", eslint, checks, findings)
        for f in files:
            if f.endswith(".xcodeproj/project.pbxproj"):
                xcodeproj(root, os.path.dirname(f), findings)
            elif os.path.basename(f) == "Package.swift":
                swiftpm(root, f, findings)
        gradle = [f for f in files if re.search(r"(^|/)build\.gradle(\.kts)?$", f)]
        if gradle and any(f.endswith((".kt", ".kts")) and "gradle" not in f for f in files):
            kotlin(root, gradle, findings)
    except (OSError, KeyError, ValueError, RuntimeError) as e:
        print(f"check-warnings couldn't read the project's settings, so it can't say warnings fail: {e}")
        return 2
    findings = [f for f in findings if f[0] not in off]
    for stack, why in off.items():
        print(f"check-warnings: {stack} is left out: {why}")
    if findings:
        n = len(findings)
        print(f"[warnings] {n} finding{'s' if n > 1 else ''}. Rule: a rule is an error, or it's off with a reason (.practices/docs/common/gates.md).")
        print("  Why: a warning that passes is read by nobody; the kit's Rust projects deny every warning, and the other stacks weren't checked (ROADMAP, \"One rule, every stack\", 4 Dec 2026).")
        for _, where, msg in findings:
            print(f"  - {where}: {msg}")
    print(f"\ncheck-warnings: {n if findings else 'no'} finding{'s' if len(findings) != 1 else ''}.")
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
