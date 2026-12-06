def compress(a,b,c):
    return a ^ b ^ c, ((a & b) | (a & c) | (b & c)) << 1

for a in range(16):
    for b in range(16):
        for c in range(16):
            s,h = compress(a,b,c)
            assert s+h == a+b+c
print("Carry-save identity checked on all 4096 four-bit triples.")
