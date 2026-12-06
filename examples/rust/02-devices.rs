fn diode(v: f64) -> f64 { 1e-12*(v/0.025).exp_m1() }
fn junction(reverse: f64, c0: f64, built_in: f64) -> f64 {
    c0/(1.0+reverse/built_in).sqrt()
}
fn main() {
    let ratio=diode(0.525)/diode(0.5);
    assert_eq!(diode(0.0),0.0);
    assert!(2.7<ratio && ratio<2.8);
    assert_eq!(junction(3.0,2.0,1.0),1.0);
    println!("Current ratio: {ratio}");
}
