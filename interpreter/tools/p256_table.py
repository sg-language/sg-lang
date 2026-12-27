"""p256_table.py > src/std/crypto/s2n/p256_table.h : the multiples of the generator of P-256 that
`std/crypto/s2n/p256.c` carries (choice 4420), worked out here from the curve alone (FIPS 186-5, SP 800-186).

Each point is x and y in the domain of Montgomery (times 2^256, modulo the prime), four words of 64 bits each, the
lowest first, as s2n-bignum's `p256_scalarmulbase` reads a table. `tests/std/crypto/ok_p256_multiples.sg` holds every
point of the file to the curve's own arithmetic."""
P = 2**256 - 2**224 + 2**192 + 2**96 - 1
G = (0x6B17D1F2E12C4247F8BCE6E563A440F277037D812DEB33A0F4A13945D898C296, 0x4FE342E2FE1A7F9B8EE7EB4A7C0F9E162BCE33576B315ECECBB6406837BF51F5)
BITS, ODD = 5, 64


def add(a, b):
    if a == b:
        slope = (3 * a[0] * a[0] - 3) * pow(2 * a[1], -1, P)
    else:
        slope = (b[1] - a[1]) * pow(b[0] - a[0], -1, P)
    x = (slope * slope - a[0] - b[0]) % P
    return x, (slope * (a[0] - x) - a[1]) % P


def lines(points):
    for point in points:
        for number in point:
            number = number * 2**256 % P
            yield "    " + ", ".join(f"0x{number >> 64 * i & 2**64 - 1:016x}" for i in range(4)) + ","


comb, base = [], G
for _ in range(256 // BITS + 1):
    row = [base]
    for _ in range(2 ** (BITS - 1) - 1):
        row.append(add(row[-1], base))
    comb += row
    base = add(row[-1], row[-1])
odd, twice = [G], add(G, G)
for _ in range(ODD - 1):
    odd.append(add(odd[-1], twice))

print("/* Written by `tools/p256_table.py`, never by hand: multiples of the generator G of P-256, each x and y in the")
print("   domain of Montgomery, four words of 64 bits each, the lowest first. */")
print()
print("#if SG_P256_MACHINE_CODE")
print(f"/* [j * 2^({BITS}i)]G for each place i of {BITS} bits of a scalar and each j from 1 to {2 ** (BITS - 1)}. */")
print(f"#define SG_P256_BITS {BITS}")
print(f"static const uint64_t sg_p256_multiples[{len(comb) * 8}] __attribute__((aligned(64))) = {{")
print("\n".join(lines(comb)))
print("};")
print("#endif")
print()
print(f"/* G, [3]G, [5]G and on to [{2 * ODD - 1}]G. */")
print(f"static const uint64_t sg_p256_odd_multiples[{ODD * 8}] = {{")
print("\n".join(lines(odd)))
print("};")
