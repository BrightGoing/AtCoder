use proconio::input;

fn check(n: usize, y: usize) -> Option<(usize, usize, usize)> {
    let thousand: usize = 1000 * n;
    if thousand < y && thousand * 10 > y {
        None
    } else {
        for a in (0..=n).rev() {
            if n + 9 * a > y {
                continue;
            }
            let b = (y - n - 9 * a) / 4;

            if a + b > n {
                continue;
            }
            let c: usize = n - a - b;
            if 10 * a + 5 * b + c == y {
                return Some((a, b, c));
            }
        }

        None
    }
}

fn main() {
    input! {
        n: usize,
        y: usize,
    }

    let y = y / 1000;

    match check(n, y) {
        Some((a, b, c)) => println!("{a} {b} {c}"),
        None => println!("-1 -1 -1"),
    }
}
