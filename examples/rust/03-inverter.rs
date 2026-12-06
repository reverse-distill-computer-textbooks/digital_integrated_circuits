fn crossing(r: f64,c: f64,f: f64,rising: bool) -> f64 {
    -r*c*(if rising { 1.0-f } else { f }).ln()
}
fn main() {
    let rise=crossing(4.0,2.0,0.5,true);
    let fall=crossing(2.0,2.0,0.5,false);
    assert_eq!(rise, crossing(4.0,2.0,0.5,false));
    assert!(fall<rise && crossing(4.0,2.0,0.8,true)>rise);
    println!("Fall/rise at 50%, in normalized time: {fall} {rise}");
}
