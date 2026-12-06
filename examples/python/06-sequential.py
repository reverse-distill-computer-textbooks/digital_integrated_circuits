class Register:
    def __init__(self):
        self.master = self.q = False
    def phase(self, clock, d):
        if clock:
            self.q = self.master
        else:
            self.master = d
        return self.q

r = Register()
assert [r.phase(c,d) for c,d in [(0,0),(0,1),(1,1),(1,0),(0,0),(1,0)]] == [0,0,1,1,1,0]
print("D can change during high phase without passing through to Q.")
