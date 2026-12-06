fn timing(period: i32,dmax: i32,dmin: i32,setup: i32,hold: i32,skew: i32) -> (i32,i32) {
    (period+skew-dmax-setup,dmin-hold-skew)
}
fn main() {
    assert_eq!(timing(100,82,18,10,12,0),(8,6));
    assert_eq!(timing(100,82,18,10,12,8),(16,-2));
    assert_eq!(timing(130,82,18,10,12,8),(46,-2));
    println!("Positive capture skew improves setup but costs hold time.");
}
