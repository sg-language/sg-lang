"""Writes src/std/tls/mozilla.sg: the roots `Roots.mozilla()` gives (choice 3390).

    python3 tools/mozilla_roots.py                    # fetches CCADB's list and writes the file
    python3 tools/mozilla_roots.py --check            # fails when the file is not what the list gives now
    python3 tools/mozilla_roots.py --from roots.csv   # the list from a file fetched before

The list is CCADB's report of the roots Mozilla includes with the trust bit of websites (`URL`
below), the same report Rust's webpki-roots is made from: each root's PEM, the date after which
Mozilla no longer trusts what it issues for TLS, and the names Mozilla allows it alone. A root with
either is left out, so the set takes nothing Mozilla would refuse; it may refuse what Mozilla takes
until such a date. Each root is written with its subject, which `openssl x509` reads, over its PEM,
in the order of their subjects, so that a change of the list is a change of lines that say which
root came or went. Run from interpreter/ with OpenSSL on the PATH.
"""

import csv
import io
import subprocess
import sys
import urllib.request

URL = "https://ccadb.my.salesforce-sites.com/mozilla/IncludedRootsDistrustTLSSSLPEMCSV?TrustBitsInclude=Websites"
OUT = "src/std/tls/mozilla.sg"


def fetch():
    with urllib.request.urlopen(URL, timeout=60) as answer:
        return answer.read().decode("utf-8")


def subject(pem):
    done = subprocess.run(["openssl", "x509", "-noout", "-subject", "-nameopt", "RFC2253"], input=pem, capture_output=True, text=True, check=True)
    return done.stdout.strip().removeprefix("subject=")


def written(text):
    rows = list(csv.DictReader(io.StringIO(text, newline="")))
    if not rows or set(rows[0]) != {"PEM", "Distrust for TLS After Date", "Mozilla Applied Constraints"}:
        sys.exit("the list does not have the three columns it had: PEM, Distrust for TLS After Date, Mozilla Applied Constraints")
    kept, left = [], []
    for row in rows:
        pem = row["PEM"].strip().strip("'").strip() + "\n"
        if not pem.startswith("-----BEGIN CERTIFICATE-----\n") or not pem.endswith("-----END CERTIFICATE-----\n"):
            sys.exit(f"a root of the list is not one certificate of PEM: {pem[:80]!r}")
        name = subject(pem)
        if row["Distrust for TLS After Date"].strip() or row["Mozilla Applied Constraints"].strip():
            left.append(name)
        else:
            kept.append((name, pem))
    if len(kept) < 100:
        sys.exit(f"the list gives {len(kept)} roots, fewer than a hundred: it is not the list it was")
    kept.sort()
    lines = [
        "// Mozilla's roots of TLS (choice 3390), which `Roots.mozilla()` gives: those CCADB lists as",
        "// included by Mozilla with the trust bit of websites, but those Mozilla trusts only until a date",
        "// or only for some names. Written by `tools/mozilla_roots.py`, which the workflow `tls` runs each",
        "// week with `--check`; not written by hand.",
        f"// {len(kept)} roots; left out:",
    ]
    lines.extend(f"//   {name}" for name in sorted(left))
    lines.append("const string MozillaRootsPem = \"\"\"")
    for name, pem in kept:
        lines.append(f"    {name}")
        lines.extend("    " + line for line in pem.splitlines())
    lines.append("    \"\"\"")
    return "\n".join(lines) + "\n"


def main():
    args = sys.argv[1:]
    check = "--check" in args
    if "--from" in args:
        with open(args[args.index("--from") + 1], encoding="utf-8") as f:
            text = f.read()
    else:
        text = fetch()
    new = written(text)
    if check:
        with open(OUT, encoding="utf-8") as f:
            if f.read() != new:
                sys.exit(f"{OUT} is not what CCADB's list gives now: run python3 tools/mozilla_roots.py and look at the change")
        print(f"{OUT} is what CCADB's list gives")
        return
    with open(OUT, "w", encoding="utf-8") as f:
        f.write(new)
    print(f"wrote {OUT}")


main()
