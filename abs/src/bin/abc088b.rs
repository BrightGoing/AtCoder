use proconio::input;

fn main() {
    input! {
        n: usize,
        mut a: [usize; n],
    }

    a.sort_by(|a, b| b.cmp(a));

    let mut count: usize = 0;

    for i in a.chunks(2) {
        let a_number = i[0];
        let b_number = *i.get(1).unwrap_or(&0);

        count += a_number - b_number;
    }

    println!("{count}");
}
