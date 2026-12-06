from itertools import product

def aoi21(a,b,c):
    down = (a and b) or c
    up = ((not a) or (not b)) and not c
    assert down != up
    return up

for a,b,c in product([False,True], repeat=3):
    assert aoi21(a,b,c) == (not ((a and b) or c))
print("All eight AOI21 input patterns establish exactly one rail.")
