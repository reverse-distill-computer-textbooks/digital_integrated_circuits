#[derive(Default)]
struct Register { master: bool,q: bool }
impl Register {
    fn phase(&mut self,c: bool,d: bool) -> bool {
        if c { self.q=self.master; } else { self.master=d; }
        self.q
    }
}
fn main() {
    let mut r=Register::default();
    let trace=[(false,false),(false,true),(true,true),(true,false),(false,false),(true,false)];
    let actual=trace.map(|(clock,d)| r.phase(clock,d));
    assert_eq!(actual,[false,false,true,true,true,false]);
    println!("D can change during high phase without passing through to Q.");
}
