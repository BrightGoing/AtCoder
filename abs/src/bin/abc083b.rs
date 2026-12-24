use proconio::input;

fn sum_digit(n: usize) -> usize {
    let number: String = n.to_string();
    let mut sum = 0;

    for s in number.chars() {
        sum += s.to_digit(10).unwrap() as usize;
    }

    sum
}

fn main() {
    input! {
        n: usize,
        a: usize,
        b: usize,
    }

    let count: usize = (1..=n).filter(|&x| (a..=b).contains(&sum_digit(x))).sum();

    println!("{count}");
}
