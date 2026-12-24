use proconio::input;

fn main() {
    input! {
        s: String
    }

    let n: u32 = s.chars().map(|c| c.to_digit(10).unwrap()).sum();

    println!("{n}");
}
