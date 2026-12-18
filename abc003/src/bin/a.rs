use proconio::input;

fn main() {
    input! {
        n: u8,
    }

    println!("{}", (1e4 as u32) / 2 * (n as u32 + 1));
}
