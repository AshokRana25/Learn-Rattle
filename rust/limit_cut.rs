// The fixed check in ordinary Rust, when the budget is cut below what is already spent.
// Build it as a release: rustc -O limit_cut.rs

fn approve(limit: u32, spent: u32, amount: u32) -> bool {
    amount <= limit - spent
}

fn set_limit(spent: u32, wanted: u32) -> u32 {
    if spent <= wanted { wanted } else { spent }
}

fn main() {
    let spent = 80;
    let wanted = 50; // The budget was 100.
    for amount in [10, 1_000_000] {
        for (how, limit) in [("limit = wanted", wanted), ("limit = set_limit(spent, wanted)", set_limit(spent, wanted))] {
            let answer = if approve(limit, spent, amount) { "PAID" } else { "refused" };
            println!("spent {spent}, budget cut to {wanted}, agent asks for {amount}, {how}: {answer}");
        }
    }
}
