#!/usr/bin/env python3
"""Writes ok_certificate_refused.in: the certificate `server` of ok_certificate.in, changed in each
way RFC 5280 or DER does not write a certificate, a line `<what was changed>|<the DER in hex>` for
each. The signature is not made again: a certificate is read before it is checked.

    python3 tests/std/tls/refused.py tests/std/tls/ok_certificate.in > tests/std/tls/ok_certificate_refused.in
"""

import base64
import re
import sys


def parse(data):
    """The elements of DER in `data`, each (tag, contents), contents parsed when constructed."""
    out = []
    i = 0
    while i < len(data):
        tag = data[i]
        length = data[i + 1]
        i += 2
        if length & 0x80:
            count = length & 0x7f
            length = int.from_bytes(data[i:i + count], "big")
            i += count
        body = data[i:i + length]
        i += length
        out.append([tag, parse(body) if tag & 0x20 else body])
    return out


def encode(elements):
    out = b""
    for tag, body in elements:
        inner = encode(body) if isinstance(body, list) else body
        n = len(inner)
        if n < 0x80:
            head = bytes([n])
        else:
            size = (n.bit_length() + 7) // 8
            head = bytes([0x80 | size]) + n.to_bytes(size, "big")
        out += bytes([tag]) + head + inner
    return out


def oid(dotted):
    numbers = [int(x) for x in dotted.split(".")]
    out = bytes([numbers[0] * 40 + numbers[1]])
    for n in numbers[2:]:
        part = [n & 0x7f]
        n >>= 7
        while n:
            part.append(0x80 | (n & 0x7f))
            n >>= 7
        out += bytes(reversed(part))
    return [0x06, out]


def extension(dotted, value, critical=False):
    fields = [oid(dotted)]
    if critical:
        fields.append([0x01, b"\xff"])
    fields.append([0x04, encode([value])])
    return [0x30, fields]


def main():
    text = open(sys.argv[1]).read()
    pem = re.search(r"== server\n-----BEGIN CERTIFICATE-----(.*?)-----END CERTIFICATE-----", text, re.S).group(1)
    der = base64.b64decode("".join(pem.split()))
    cases = []

    def case(what, changed):
        cases.append(f"{what}|{changed.hex()}")

    def tree():
        return parse(der)

    def changed(edit):
        t = tree()
        edit(t[0][1], t[0][1][0][1])
        return encode(t)

    # TBSCertificate: [0] version, serial, signature, issuer, validity, subject, spki, [3] extensions.
    case("a byte after the certificate", der + b"\x00")
    case("the certificate cut short", der[:-10])
    case("a length in more bytes than it needs", der[:1] + b"\x83\x00" + der[2:])

    def version(cert, tbs):
        tbs[0][1][0][1] = b"\x03"
    case("version 4", changed(version))

    def no_version(cert, tbs):
        del tbs[0]
    case("extensions in a certificate of version 1", changed(no_version))

    def algorithm(cert, tbs):
        tbs[2] = [0x30, [oid("1.2.840.10045.4.3.4")]]
    case("the two algorithms differ", changed(algorithm))

    def sha1(cert, tbs):
        cert[1] = [0x30, [oid("1.2.840.10045.4.1")]]
        tbs[2] = [0x30, [oid("1.2.840.10045.4.1")]]
    case("signed with SHA-1 (read, refused when checked)", changed(sha1))

    def time(value):
        def edit(cert, tbs):
            tbs[4][1][0] = [0x17, value]
        return edit
    case("a time with an offset", changed(time(b"260101000000+0000")))
    case("a time of month 13", changed(time(b"261301000000Z")))
    case("a time of 31 February", changed(time(b"260231000000Z")))
    case("a time without seconds", changed(time(b"2601010000Z")))
    case("a time of digits that are not", changed(time(b"26010100000aZ")))

    def generalized(cert, tbs):
        tbs[4][1][1] = [0x18, b"99991231235959Z"]
    case("a time of the year 9999 (read)", changed(generalized))

    def no_time(cert, tbs):
        tbs[4][1][0] = [0x13, b"260101000000Z"]
    case("a time that is a PrintableString", changed(no_time))

    def extensions(cert, tbs):
        return tbs[7][1][0][1]

    def twice(cert, tbs):
        exts = extensions(cert, tbs)
        exts.append(exts[-1])
    case("an extension twice", changed(twice))

    def critical_false(cert, tbs):
        exts = extensions(cert, tbs)
        exts[0][1].insert(1, [0x01, b"\x00"])
    case("critical written FALSE", changed(critical_false))

    def add(ext):
        def edit(cert, tbs):
            extensions(cert, tbs).append(ext)
        return edit

    def replace(dotted, value, critical=False):
        def edit(cert, tbs):
            exts = extensions(cert, tbs)
            for i, e in enumerate(exts):
                if e[1][0][1] == oid(dotted)[1]:
                    exts[i] = extension(dotted, value, critical)
                    return
            exts.append(extension(dotted, value, critical))
        return edit

    san = "2.5.29.17"
    case("an alternative name not ASCII", changed(replace(san, [0x30, [[0x82, "café.example.com".encode()]]])))
    case("an address of 5 bytes", changed(replace(san, [0x30, [[0x87, b"\x01\x02\x03\x04\x05"]]])))
    case("no alternative names in their SEQUENCE", changed(replace(san, [0x30, []])))
    case("a length of path for a certificate that is not a CA", changed(replace("2.5.29.19", [0x30, [[0x02, b"\x00"]]], True)))
    case("cA written FALSE", changed(replace("2.5.29.19", [0x30, [[0x01, b"\x00"]]], True)))
    case("a negative length of path", changed(replace("2.5.29.19", [0x30, [[0x01, b"\xff"], [0x02, b"\xff"]]], True)))
    case("a key usage of no bits", changed(replace("2.5.29.15", [0x03, b"\x00"], True)))
    case("no uses in the extended key usage", changed(replace("2.5.29.37", [0x30, []])))
    case("the id of the subject's key critical", changed(add(extension("2.5.29.14", [0x04, b"\x01" * 20], True))))
    case("the access to the authority's information empty", changed(add(extension("1.3.6.1.5.5.7.1.1", [0x30, []]))))
    case("a constraint of names with a minimum", changed(add(extension("2.5.29.30", [0x30, [[0xa0, [[0x30, [[0x82, b"example.com"], [0x80, b"\x01"]]]]]]], True))))
    case("constraints of names empty", changed(add(extension("2.5.29.30", [0x30, []], True))))
    case("a constraint of addresses of 5 bytes", changed(add(extension("2.5.29.30", [0x30, [[0xa0, [[0x30, [[0x87, b"\x01\x02\x03\x04\x05"]]]]]]], True))))
    case("a constraint of names that ends in a point", changed(add(extension("2.5.29.30", [0x30, [[0xa1, [[0x30, [[0x82, b"example.com."]]]]]]], True))))
    case("a constraint of names with an empty part", changed(add(extension("2.5.29.30", [0x30, [[0xa1, [[0x30, [[0x82, b"a..example.com"]]]]]]], True))))
    case("a constraint of a name of no kind", changed(add(extension("2.5.29.30", [0x30, [[0xa1, [[0x30, [[0x89, b"example.com"]]]]]]], True))))
    case("a constraint of the names below one, and one of a URI (read)", changed(add(extension("2.5.29.30", [0x30, [[0xa1, [[0x30, [[0x82, b".example.com"]]], [0x30, [[0x86, b".example.com"]]]]]]], True))))
    case("an unknown extension, critical (read, refused when checked)", changed(add(extension("1.3.6.1.4.1.99999.1", [0x05, b""], True))))

    def empty_subject(cert, tbs):
        tbs[5] = [0x30, []]
    case("no subject, and alternative names not critical", changed(empty_subject))

    def empty_subject_critical(cert, tbs):
        tbs[5] = [0x30, []]
        replace(san, [0x30, [[0x82, b"api.example.com"]]], True)(cert, tbs)
    case("no subject, and alternative names critical (read)", changed(empty_subject_critical))

    def ca_empty_subject(cert, tbs):
        tbs[5] = [0x30, []]
        replace(san, [0x30, [[0x82, b"api.example.com"]]], True)(cert, tbs)
        replace("2.5.29.19", [0x30, [[0x01, b"\xff"]]], True)(cert, tbs)
    case("a CA that names no subject", changed(ca_empty_subject))

    def unique(cert, tbs):
        tbs.insert(7, [0x81, b"\x00\x01"])
    case("an issuer's unique id (read)", changed(unique))

    def unique_v1(cert, tbs):
        del tbs[0]
        del tbs[-1]
        tbs.append([0x81, b"\x00\x01"])
    case("an issuer's unique id in version 1", changed(unique_v1))

    def after(cert, tbs):
        tbs.append([0x05, b""])
    case("more after the extensions", changed(after))

    def bits(cert, tbs):
        cert[2] = [0x03, b"\x01" + cert[2][1][1:]]
    case("a signature of bits unused", changed(bits))

    for line in cases:
        print(line)


main()
