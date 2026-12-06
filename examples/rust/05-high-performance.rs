fn budget(cap: f64,swing: f64,i: f64,vdd: f64) -> (f64,f64) {
    (cap*swing/i,vdd*i)
}
fn main() {
    let fast=budget(2e-15,0.2,1e-4,1.2);
    let wide=budget(2e-15,0.4,1e-4,1.2);
    assert!((wide.0/fast.0-2.0).abs()<1e-12);
    assert_eq!(wide.1,fast.1);
    println!("Reduced swing halves ideal charge time without reducing bias power.");
}
