fn pareto(points: &[(&str, u32, u32)]) -> Vec<usize> {
    points.iter().enumerate().filter_map(|(i, &(_, d, e))| {
        let dominated = points.iter().any(|&(_, d2, e2)| d2 <= d && e2 <= e && (d2,e2) != (d,e));
        (!dominated).then_some(i)
    }).collect()
}
fn main() {
    let p = [("fast",2,7),("eco",5,3),("worse",6,4),("even",4,4)];
    let front=pareto(&p);
    assert_eq!(front,vec![0,1,3]);
    println!("{:?}",front.iter().map(|&i| p[i]).collect::<Vec<_>>());
}
