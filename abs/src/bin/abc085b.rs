use proconio::input;

fn main() {
    input! {
        n: usize,
        mut d: [usize; n],
    }

    d.sort_by(|a, b| a.cmp(b));
    d.dedup();

    println!("{}", d.len());
}
