use proconio::input;
use std::cmp::max;

fn main() {
    input! {
        x: u128,
        y: i128,
    }

    println!("{}", max(x as i128, y));
}
