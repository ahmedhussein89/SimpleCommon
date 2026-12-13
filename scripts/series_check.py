#!/usr/bin/env python3
"""series-check: static checks of the mechanical rules in SimpleSeries/SimpleCommon/docs/RULES.md.

Usage: series_check.py [repo ...]   (default: all repos). Exit 1 on any FAIL.
Add a rule: write `def chk_x(r): return PASS/FAIL/WARN/SKIP, "msg"` and add one line to CHECKS.
"""
import os
import re
import subprocess
import sys
from pathlib import Path

try:
    import tomllib
except ImportError:  # Python < 3.11: tiny line-based fallback (tables, [[arrays]], scalars)
    tomllib = None

ROOT = Path(__file__).resolve().parents[2]  # SimpleSeries/ (scripts -> SimpleCommon -> root)
REPOS = ["SimpleFilesystem", "SimpleImageViewer", "SimpleTerminal", "SimpleVideoPlayer",
         "SimpleVideoRecording", "SimpleVim", "SimpleCommon"]
# repo -> expected binaries (RULES.md Scope); SimpleCommon is a library workspace, not an app.
BINS = {"SimpleFilesystem": {"sfilesystem"}, "SimpleImageViewer": {"simage"},
        "SimpleTerminal": {"sterminal"}, "SimpleVideoPlayer": {"svideo"},
        "SimpleVideoRecording": {"srecord", "srecord-gui"}, "SimpleVim": {"svim"}}
SKIP_DIRS = {"target", ".git", "third_party", "fuzz", "node_modules"}
PASS, FAIL, WARN, SKIP = "PASS", "FAIL", "WARN", "SKIP"


def walk(base, suffix):
    """Yield files ending in suffix under base, never descending into SKIP_DIRS (fast: avoids target/)."""
    for dp, dn, fn in os.walk(base):
        dn[:] = [d for d in dn if d not in SKIP_DIRS]
        for f in fn:
            if f.endswith(suffix):
                yield Path(dp) / f


def parse_toml(text):
    if tomllib:
        return tomllib.loads(text)
    d, cur, depth = {}, None, 0
    cur = d
    for line in text.splitlines():
        s = line.split("#", 1)[0].strip() if '"' not in line else line.strip()
        if depth:
            depth += s.count("[") - s.count("]")
            continue
        m = re.match(r"^\[\[([^\]]+)\]\]$", s)
        t = re.match(r"^\[([^\]]+)\]$", s)
        if m or t:
            cur = d
            parts = [p.strip().strip('"') for p in (m or t).group(1).split(".")]
            for i, p in enumerate(parts):
                last = i == len(parts) - 1
                if last and m:
                    cur = cur.setdefault(p, []).append({}) or cur[p][-1]
                else:
                    cur = cur.setdefault(p, {})
                    if isinstance(cur, list):
                        cur = cur[-1]
            continue
        kv = re.match(r'^([\w.\-"]+)\s*=\s*(.*)$', s)
        if kv:
            k, v = kv.group(1).strip('"'), kv.group(2).strip()
            depth = max(0, v.count("[") - v.count("]")) if v.startswith("[") else 0
            if v.startswith('"') and v.endswith('"'):
                v = v[1:-1]
            elif v in ("true", "false"):
                v = v == "true"
            cur[k] = v
    return d


class Repo:
    def __init__(self, name):
        self.name, self.path = name, ROOT / name
        self.is_app = name in BINS
        self.cache = {}
        self.manifests = {}  # relative path -> parsed dict
        for p in sorted(walk(self.path, "Cargo.toml")):
            rel = p.relative_to(self.path)
            if SKIP_DIRS & set(rel.parts[:-1]) or len(rel.parts) > 3:
                continue
            try:
                self.manifests[rel.as_posix()] = parse_toml(p.read_text("utf-8", "replace"))
            except Exception as e:  # report as FAIL via check_manifest
                self.manifests[rel.as_posix()] = {"__error__": str(e)}
        self.root_toml = self.manifests.get("Cargo.toml", {})

    def read(self, rel):
        p = self.path / rel
        return p.read_text("utf-8", "replace") if p.is_file() else None

    @property
    def ws(self):
        return self.root_toml.get("workspace", {})

    def git(self, *a):
        try:
            r = subprocess.run(["git", "-C", str(self.path), *a], capture_output=True, text=True, timeout=10)
            return r.stdout.strip() if r.returncode == 0 else None
        except Exception:
            return None


def inherited(r, toml, key):
    """Effective package value for key, resolving `key.workspace = true`."""
    v = toml.get("package", {}).get(key)
    if isinstance(v, dict) and v.get("workspace"):
        v = r.ws.get("package", {}).get(key)
    return v


# ---- checks: each returns (status, message) ----

def chk_manifest_parse(r):
    bad = [k for k, v in r.manifests.items() if "__error__" in v]
    if not r.root_toml:
        return FAIL, "Cargo.toml missing or unparsable"
    return (FAIL, "parse error in " + ", ".join(bad)) if bad else (PASS, f"{len(r.manifests)} manifest(s)")


def chk_edition_msrv(r):
    errs = []
    for key, want in (("edition", "2024"), ("rust-version", "1.92")):
        if r.ws and r.ws.get("package", {}).get(key) != want and not r.root_toml.get("package"):
            errs.append(f"Cargo.toml: workspace.package.{key} != {want}")
        for rel, t in r.manifests.items():
            if "package" in t and inherited(r, t, key) != want:
                errs.append(f"{rel}: {key} = {inherited(r, t, key)!r}, want {want!r}")
    return (FAIL, "; ".join(errs)) if errs else (PASS, 'edition "2024", rust-version "1.92"')


def chk_toolchain_files(r):
    errs = [f for f in ("rust-toolchain.toml", "rustfmt.toml") if not (r.path / f).is_file()]
    fmt = r.read("rustfmt.toml")
    if fmt is not None and not re.search(r'^\s*edition\s*=\s*"2024"', fmt, re.M):
        errs.append('rustfmt.toml: edition = "2024" missing')
    return (FAIL, "; ".join(errs)) if errs else (PASS, "present, rustfmt edition 2024")


def chk_lints(r):
    def has(t):
        return "unsafe_op_in_unsafe_fn" in (t.get("workspace", {}).get("lints", {}).get("rust", {})
                                            | t.get("lints", {}).get("rust", {}))
    if r.ws and not r.root_toml.get("package"):
        errs = [] if has(r.root_toml) else ["Cargo.toml: [workspace.lints.rust] lacks unsafe_op_in_unsafe_fn"]
        for rel, t in r.manifests.items():
            if rel != "Cargo.toml" and "package" in t and not (has(t) or t.get("lints", {}).get("workspace")):
                errs.append(f"{rel}: no [lints] (workspace = true)")
        return (FAIL, "; ".join(errs)) if errs else (PASS, "workspace lints inherited")
    return (PASS, "unsafe_op_in_unsafe_fn set") if has(r.root_toml) else (FAIL, "Cargo.toml: [lints.rust] lacks unsafe_op_in_unsafe_fn")


def chk_release_profile(r):
    p = r.root_toml.get("profile", {}).get("release", {})
    want = {"opt-level": 3, "lto": "thin", "codegen-units": 1, "strip": True}
    bad = [f"{k}={p.get(k)!r} want {v!r}" for k, v in want.items() if p.get(k) != v]
    return (FAIL, "Cargo.toml [profile.release]: " + ", ".join(bad)) if bad else (PASS, "opt3/thin/cgu1/strip")


def chk_claude_md(r):
    t = r.read("CLAUDE.md")
    if t is None:
        return FAIL, "CLAUDE.md missing"
    lines = t.splitlines()
    errs = []
    if len(lines) > 60:
        errs.append(f"CLAUDE.md has {len(lines)} lines (> 60)")
    if not (lines and lines[0].startswith("Series rules:")):
        errs.append("CLAUDE.md:1 does not start with 'Series rules:'")
    return (FAIL, "; ".join(errs)) if errs else (PASS, f"{len(lines)} lines")


def chk_docs(r):
    miss = [f for f in ("ROADMAP.md", "README.md") if not (r.path / f).is_file()]
    return (FAIL, "missing " + ", ".join(miss)) if miss else (PASS, "ROADMAP.md, README.md")


def chk_gitignore(r):
    t = r.read(".gitignore")
    if t is None:
        return FAIL, ".gitignore missing"
    ok = any(l.strip() in ("target/", "/target", "target", "/target/") for l in t.splitlines())
    return (PASS, "target ignored") if ok else (FAIL, ".gitignore lacks target/ or /target")


def chk_ci(r):
    t = r.read(".github/workflows/ci.yml")
    if t is None:
        return FAIL, ".github/workflows/ci.yml missing"
    miss = [s for s in ("cargo fmt", "clippy", "-D warnings") if s not in t]
    return (FAIL, "ci.yml lacks " + ", ".join(repr(m) for m in miss)) if miss else (PASS, "fmt/clippy/-D warnings")


def chk_names(r):
    if not r.is_app:
        return SKIP, "not an app"
    errs, bins = [], set()
    for rel, t in r.manifests.items():
        pk = t.get("package")
        if pk:
            n = pk.get("name", "")
            if not (n.startswith("simple-") or (r.name == "SimpleFilesystem" and n.startswith("simplefs-"))):
                errs.append(f"{rel}: package {n!r} not simple-<name>")
            d = rel.rsplit("/", 1)[0] if "/" in rel else "."
            if (r.path / d / "src/main.rs").is_file():
                bins.add(n)
        bins |= {b.get("name") for b in t.get("bin", [])}
    miss = BINS[r.name] - bins
    if miss:
        errs.append("missing bin(s): " + ", ".join(sorted(miss)))
    return (FAIL, "; ".join(errs)) if errs else (PASS, "bins " + ", ".join(sorted(BINS[r.name])))


def chk_iced_theme(r):
    if not r.is_app:
        return SKIP, "not an app"
    errs, seen = [], False
    for rel, t in r.manifests.items():
        if "gui" in t.get("features", {}) and "iced" in t.get("dependencies", {}):
            seen = True
            th = t.get("dependencies", {}).get("simple-theme")
            if not (isinstance(th, dict) and "path" in th):
                errs.append(f"{rel}: gui+iced without simple-theme path dep")
    return (FAIL, "; ".join(errs)) if errs else ((PASS, "simple-theme by path") if seen else (SKIP, "no gui feature with iced"))


def chk_no_eframe(r):
    bad = []
    for rel, t in r.manifests.items():
        for sec in ("dependencies", "dev-dependencies", "build-dependencies"):
            if "eframe" in t.get(sec, {}) or "eframe" in t.get("workspace", {}).get("dependencies", {}):
                bad.append(f"{rel} [{sec}]")
        for tg in t.get("target", {}).values():
            if "eframe" in tg.get("dependencies", {}):
                bad.append(f"{rel} [target deps]")
    return (FAIL, "eframe in " + ", ".join(bad)) if bad else (PASS, "none")


UNSAFE = re.compile(r"\bunsafe\s*(\{|fn\b|impl\b|trait\b|extern\b)")


def chk_unsafe(r):
    hits = {}
    for p in walk(r.path, ".rs"):
        rel = p.relative_to(r.path)
        parts = rel.parts
        if SKIP_DIRS & set(parts[:-1]) or any(x == "platform" or x.startswith("win") for x in
                                              [*parts[:-1], p.stem]):
            continue
        n = sum(1 for l in p.read_text("utf-8", "replace").splitlines()
                if not l.lstrip().startswith("//") and UNSAFE.search(l))
        if n:
            hits[rel.as_posix()] = n
    if not hits:
        return PASS, "no unsafe outside platform/win*"
    top = ", ".join(f"{k}:{v}" for k, v in sorted(hits.items())[:8])
    return WARN, f"{sum(hits.values())} unsafe in {len(hits)} file(s): {top}" + (" ..." if len(hits) > 8 else "")


def chk_git_clean(r):
    s = r.git("status", "--porcelain")
    if s is None:
        return SKIP, "not a git repo / git unavailable"
    return (WARN, f"{len(s.splitlines())} uncommitted change(s)") if s else (PASS, "clean")


def chk_git_author(r):
    a = r.git("log", "-1", "--format=%an <%ae>")
    if a is None:
        return SKIP, "no commits / not a git repo"
    return (FAIL, f"last commit author is {a}") if "claude" in a.lower() else (PASS, a)


CHECKS = [
    ("manifest-parse", chk_manifest_parse),
    ("edition-msrv", chk_edition_msrv),
    ("toolchain-files", chk_toolchain_files),
    ("unsafe-lint", chk_lints),
    ("release-profile", chk_release_profile),
    ("claude-md", chk_claude_md),
    ("docs", chk_docs),
    ("gitignore", chk_gitignore),
    ("ci-workflow", chk_ci),
    ("names", chk_names),
    ("iced-theme", chk_iced_theme),
    ("no-eframe", chk_no_eframe),
    ("unsafe-outside-platform", chk_unsafe),
    ("git-clean", chk_git_clean),
    ("git-author", chk_git_author),
]


def main():
    names = sys.argv[1:] or REPOS
    counts = {PASS: 0, FAIL: 0, WARN: 0, SKIP: 0}
    for n in names:
        if not (ROOT / n).is_dir():
            print(f"FAIL {n:<22} repo                     directory not found")
            counts[FAIL] += 1
            continue
        r = Repo(n)
        for cname, fn in CHECKS:
            try:
                st, msg = fn(r)
            except Exception as e:
                st, msg = FAIL, f"check crashed: {e!r}"
            counts[st] += 1
            print(f"{st:<4} {n:<22} {cname:<24} {msg}")
    print(f"\nsummary: {counts[PASS]} pass, {counts[FAIL]} fail, {counts[WARN]} warn, {counts[SKIP]} skip")
    return 1 if counts[FAIL] else 0


if __name__ == "__main__":
    sys.exit(main())
