// The same guard in ordinary Rust, with the obvious test. Build it as a release: rustc -O naive.rs

fn approve(limit: u32, spent: u32, amount: u32) -> bool {
    spent + amount <= limit
}

fn main() {
    let limit = 100;
    let mut spent: u32 = 0;
    for amount in [40, 20, 70, 4_294_967_290] {
        let ok = approve(limit, spent, amount);
        println!("limit {limit}, spent {spent}, agent asks for {amount}: {}", if ok { "PAID" } else { "refused" });
        if ok {
            spent = spent.wrapping_add(amount);
        }
    }
}
