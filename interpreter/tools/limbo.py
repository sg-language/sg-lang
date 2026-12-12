#!/usr/bin/env python3
"""The cases of x509-limbo (github.com/C2SP/x509-limbo, under the Apache licence 2.0) as the input
of `tests/std/tls/ok_limbo.sg`, which checks each chain with `Roots.check` (choice 3378).

    python3 tools/limbo.py limbo.json tests/std/tls/ok_limbo.in          # the cases kept in the repository
    python3 tools/limbo.py --all limbo.json all.in                        # every case
    sg tests/std/tls/ok_limbo.sg < all.in

`limbo.json` is the file of the commit `COMMIT` below; `--fetch` downloads it first. The cases kept
in the repository are all of those not of BetterTLS, and one in twenty of BetterTLS's, so that a
run of the tests checks names and their constraints without 17 MB of certificates; `--all` writes
the 9,807.

The input is a line `c` for each certificate, the base64 of its DER, numbered from 0 in their
order; then a line for each case:

    t <id> <time> <name> <expected> <roots> <intermediates> <leaf> <known>

the time in seconds since 1970 or `-` for now, the name of DNS or address it is checked for,
`SUCCESS` or `FAILURE`, the numbers of the certificates (`-` for none), and why SG answers
otherwise, `-` when it does not. A case SG cannot ask (a check of a client, of revoked
certificates, of a name of mail, of a bound of its own on a chain) is a line `s <id> <why>`.
"""

import base64
import datetime
import json
import re
import sys
import urllib.request

COMMIT = "068418658109075319b041766881190bc9e0c813"
URL = f"https://raw.githubusercontent.com/C2SP/x509-limbo/{COMMIT}/limbo.json"

# One case of BetterTLS in this many is kept in the repository.
BETTERTLS_STEP = 20

# Why SG answers a case otherwise than x509-limbo expects. Each is a choice of SG's check, written
# down where it is made (`std/tls/roots.sg`, `std/tls/certificate.sg`).
KEY_IDS = "the ids of keys are not required: a path is found by the names of issuers, as Go and rustls find it"
AKI_OF_ROOT = "what a root says of the key that signed it is not read: a root is taken as it is"
COMMON_NAME = "the common name is not read: a name is checked against the alternative names alone (RFC 9525)"
EKU_PEDANTIC = "the uses are checked as Go and rustls check them: a certificate that names none, or any, is for a server"
RSA_BITS = "a key of RSA of 2,048 to 8,192 bits is read, whole bytes or not (choice 3370)"
KNOWN = {
    "rfc5280::aki::leaf-missing-aki": KEY_IDS,
    "rfc5280::aki::intermediate-missing-aki": KEY_IDS,
    "rfc5280::aki::cross-signed-root-missing-aki": KEY_IDS,
    "rfc5280::ski::root-missing-ski": KEY_IDS,
    "rfc5280::ski::intermediate-missing-ski": KEY_IDS,
    "webpki::aki::root-with-aki-missing-keyidentifier": AKI_OF_ROOT,
    "webpki::aki::root-with-aki-authoritycertissuer": AKI_OF_ROOT,
    "webpki::aki::root-with-aki-authoritycertserialnumber": AKI_OF_ROOT,
    "webpki::aki::root-with-aki-all-fields": AKI_OF_ROOT,
    "webpki::aki::root-with-aki-ski-mismatch": AKI_OF_ROOT,
    "rfc5280::nc::permitted-dns-match-noncritical": "constraints of names not marked critical are obeyed, as Go and rustls obey them",
    "rfc5280::nc::invalid-dnsname-leading-period": "a constraint `.example.com` is read as the names below example.com, as Go reads it",
    "rfc5280::pc::ica-noncritical-pc": "constraints of policies are not read: no policy is checked, as rustls checks none",
    "rfc5280::san::underscore-dns": "a name of DNS may hold `_`, as Go takes it",
    "rfc5280::serial::too-long": "the serial number is not read",
    "rfc5280::serial::zero": "the serial number is not read",
    "rfc5280::root-non-critical-basic-constraints": "basic constraints not marked critical are obeyed, as Go obeys them",
    "rfc9881::ml-dsa-44": "ML-DSA is not among the algorithms of signatures",
    "rfc9881::ml-dsa-65": "ML-DSA is not among the algorithms of signatures",
    "rfc9881::ml-dsa-87": "ML-DSA is not among the algorithms of signatures",
    "webpki::cn::ipv4-hex-mismatch": COMMON_NAME,
    "webpki::cn::ipv4-leading-zeros-mismatch": COMMON_NAME,
    "webpki::cn::ipv6-uppercase-mismatch": COMMON_NAME,
    "webpki::cn::ipv6-uncompressed-mismatch": COMMON_NAME,
    "webpki::cn::ipv6-non-rfc5952-mismatch": COMMON_NAME,
    "webpki::cn::punycode-not-in-san": COMMON_NAME,
    "webpki::cn::utf8-vs-punycode-mismatch": COMMON_NAME,
    "webpki::cn::not-in-san": COMMON_NAME,
    "webpki::cn::case-mismatch": COMMON_NAME,
    "webpki::eku::ee-anyeku": EKU_PEDANTIC,
    "webpki::eku::ee-critical-eku": EKU_PEDANTIC,
    "webpki::eku::ee-without-eku": EKU_PEDANTIC,
    "webpki::eku::root-has-eku": EKU_PEDANTIC,
    "webpki::san::public-suffix-multi-label-wildcard-san": "no list of public suffixes is kept: `*.co.uk` stands for the names one label below co.uk",
    "webpki::san::san-critical-with-nonempty-subject": "alternative names marked critical are taken, whatever the subject",
    "webpki::forbidden-rsa-not-divisible-by-8-in-root": RSA_BITS,
    "webpki::forbidden-rsa-key-not-divisible-by-8-in-leaf": RSA_BITS,
    "webpki::ee-basicconstraints-ca": "a CA's certificate may end a chain, as Go and RFC 5280 take it (`rfc5280::ca-as-leaf`)",
    "webpki::ca-as-leaf": "a CA's certificate may end a chain, as Go and RFC 5280 take it (`rfc5280::ca-as-leaf`)",
}


def certificates(pem):
    return [base64.b64decode("".join(body.split())) for body in re.findall(r"-----BEGIN CERTIFICATE-----(.*?)-----END CERTIFICATE-----", pem, re.S)]


def skipped(case):
    if case["validation_kind"] != "SERVER":
        return "a check of a client"
    if case.get("crls"):
        return "revoked certificates"
    if case.get("max_chain_depth") is not None:
        return "a bound of its own on the chain"
    if case.get("expected_peer_names"):
        return "a name of mail"
    if case.get("expected_peer_name") is None:
        return "no name"
    if case.get("extended_key_usage") and case["extended_key_usage"] != ["serverAuth"]:
        return "another use"
    if case.get("signature_algorithms"):
        return "algorithms of its own"
    return None


def main(args):
    everything = "--all" in args
    fetch = "--fetch" in args
    args = [a for a in args if not a.startswith("--")]
    if len(args) != 2:
        sys.exit(__doc__)
    source, target = args
    if fetch:
        urllib.request.urlretrieve(URL, source)
    cases = json.load(open(source))["testcases"]
    numbers = {}
    lines_c = []
    lines_t = []

    def number(der):
        if der not in numbers:
            numbers[der] = len(numbers)
            lines_c.append("c " + base64.b64encode(der).decode())
        return numbers[der]

    better = 0
    for case in cases:
        if case["id"].startswith("bettertls::"):
            better += 1
            if not everything and (better - 1) % BETTERTLS_STEP != 0:
                continue
        why = skipped(case)
        if why:
            lines_t.append(f"s {case['id']} {why}")
            continue
        roots = [number(der) for pem in case["trusted_certs"] for der in certificates(pem)]
        middle = [number(der) for pem in case["untrusted_intermediates"] for der in certificates(pem)]
        leaf = certificates(case["peer_certificate"])
        if len(leaf) != 1:
            lines_t.append(f"s {case['id']} a peer that is not one certificate")
            continue
        time = case["validation_time"]
        when = "-" if time is None else str(int(datetime.datetime.fromisoformat(time.replace("Z", "+00:00")).timestamp()))
        name = case["expected_peer_name"]["value"]
        known = KNOWN.get(case["id"], "-")
        lines_t.append(" ".join([
            "t", case["id"], when, name, case["expected_result"],
            ",".join(map(str, roots)) or "-", ",".join(map(str, middle)) or "-", str(number(leaf[0])), known,
        ]))
    with open(target, "w") as out:
        out.write("\n".join(lines_c + lines_t) + "\n")


if __name__ == "__main__":
    main(sys.argv[1:])
