fn compress(a: u16,b: u16,c: u16) -> (u16,u16) {
    (a^b^c,((a&b)|(a&c)|(b&c))<<1)
}
fn main() {
    for a in 0..16 { for b in 0..16 { for c in 0..16 {
        let (s,h)=compress(a,b,c);
        assert_eq!(s+h,a+b+c);
    }}}
    println!("Carry-save identity checked on all 4096 four-bit triples.");
}
