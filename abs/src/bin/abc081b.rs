use proconio::input;

fn devide(a: &[u32]) -> Option<Vec<u32>> {
    a.iter()
        .map(|c| if c % 2 == 0 { Some(c / 2) } else { None })
        .collect()
}

fn main() {
    input! {
        n: u8,
        mut a: [u32; n],
    }

    let mut count = 0;

    while let Some(next) = devide(&a) {
        a = next;
        count += 1;
    }

    println! {"{count}"}
}
