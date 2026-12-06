fn delay(raw: f64,segments: u32,overhead: f64) -> f64 {
    raw/f64::from(segments)+f64::from(segments-1)*overhead
}
fn main() {
    assert_eq!(delay(72.0,2,0.0),36.0);
    let n=(1..=8).min_by(|&a,&b| delay(72.0,a,8.0).partial_cmp(&delay(72.0,b,8.0)).unwrap());
    assert_eq!(n,Some(3));
    assert!(delay(72.0,8,8.0)>delay(72.0,3,8.0));
    println!("Best modeled segment count with repeater overhead: 3.");
}
