use proconio::input;

fn main() {
    input! {n: u8}

    match n % 3 {
        0 => println!("YES"),
        _ => println!("NO")
    }
}
