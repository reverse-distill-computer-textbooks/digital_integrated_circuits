fn cost(engineering: u64, good_die: u64, package: u64, test: u64, n: u64) -> u64 {
    engineering+(good_die+package+test)*n
}
fn main() {
    let low=|n| cost(20_000,6,1,1,n);
    let high=|n| cost(100_000,2,1,1,n);
    assert!(low(10_000)<high(10_000));
    assert_eq!(low(20_000),high(20_000));
    assert!(low(40_000)>high(40_000));
    println!("Break-even at 20,000 finished units.");
}
