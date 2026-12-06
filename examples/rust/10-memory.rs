fn share(cv: f64,cc: f64,lv: f64,lc: f64) -> f64 { (cv*cc+lv*lc)/(cc+lc) }
fn main() {
    let hi=share(1.0,1.0,0.5,9.0);
    let lo=share(0.0,1.0,0.5,9.0);
    assert!((hi-0.55).abs()<1e-12 && (lo-0.45).abs()<1e-12);
    assert!(hi-0.5>0.04 && 0.5-lo>0.04);
    assert!(share(1.0,1.0,0.5,99.0)-0.5<0.04);
    println!("Adding bitline capacitance erodes differential read margin.");
}
