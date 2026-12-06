fn aoi21(a: bool,b: bool,c: bool) -> bool {
    let down=(a && b) || c;
    let up=(!a || !b) && !c;
    assert_ne!(down,up);
    up
}
fn main() {
    for a in [false,true] {for b in [false,true] {for c in [false,true] {
        assert_eq!(aoi21(a,b,c),!((a && b)||c));
    }}}
    println!("All eight AOI21 input patterns establish exactly one rail.");
}
