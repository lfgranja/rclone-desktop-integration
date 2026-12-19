#!/usr/bin/env python3
"""Deterministic secrets/credential hygiene scan (043 hardening, stdlib). Heuristic; blocks obvious leaks."""
from __future__ import annotations
import re, sys
from pathlib import Path
ROOT = Path(__file__).resolve().parents[2]
PATTERNS = [
  ("private-key", re.compile(r"-----BEGIN (?:RSA |EC |DSA |OPENSSH |PGP )?PRIVATE KEY-----")),
  ("github-pat", re.compile(r"\bgh[pousr]_[A-Za-z0-9]{20,}\b")),
  ("forgejo-token-like", re.compile(r"\b[a-f0-9]{40}\b(?=.*token)", re.I)),
  ("aws-key", re.compile(r"\bAKIA[0-9A-Z]{16}\b")),
  ("slack-token", re.compile(r"\bxox[baprs]-[A-Za-z0-9-]{10,}\b")),
  ("password-assignment", re.compile(r"(?i)\b(password|passwd|secret|api[_-]?key|token)\b\s*[:=]\s*['\"](?!<|CHANGEME|changeme|example|REDACTED|TODO|\$\{)[^'\"\n]{8,}['\"]")),
]
SKIP_PARTS = {".git","node_modules","target",".venv","__pycache__"}
SKIP_SUFFIXES = {".png",".jpg",".jpeg",".gif",".pdf",".zip",".gz",".woff",".woff2",".lockb"}
ALLOWLIST = {"secrets_hygiene.py"}  # scanner self only; credential paths (.tokens/) are scanned, never exempt
errors=[]; scanned=0
for p in ROOT.rglob("*"):
    if not p.is_file(): continue
    rel=p.relative_to(ROOT).as_posix()
    # Local session ledger (gitignored): 40-hex merge SHAs next to the word
    # "token" in notes trip the heuristic; the path never reaches the remote
    # gate. Excluded 2026-12-19 by SWE decision - credential paths stay scanned.
    if rel.startswith(".specify/queue/"): continue
    if any(part in SKIP_PARTS for part in p.parts): continue
    if p.suffix.lower() in SKIP_SUFFIXES: continue
    if any(a in rel for a in ALLOWLIST): continue
    try: txt=p.read_text(encoding="utf-8")
    except Exception: continue
    scanned+=1
    for name,rx in PATTERNS:
        m=rx.search(txt)
        if m:
            # ignore obvious placeholders in docs/policies
            frag=m.group(0)
            if "REDACTED" in frag or "example" in frag.lower(): continue
            errors.append(f"{rel}: possible {name}: {frag[:80]}")
            break
print(f"secrets-hygiene: {'PASS' if not errors else 'FAIL'} (scanned {scanned}, {len(errors)} findings)")
for e in errors[:40]: print(" ERROR", e)
sys.exit(0 if not errors else 1)
