use proconio::input;

fn main() {
    input! {
        a: u16,
        b: u16,
    }

    match (a * b) % 2 {
        0 => println!("Even"),
        1 => println!("Odd"),
        _ => unreachable!(),
    }
}
