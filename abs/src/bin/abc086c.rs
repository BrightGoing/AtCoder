use proconio::input;

fn main() {
    input! {
        n: isize,
        position: [(isize, isize, isize); n],
    }

    let mut flag: bool = false;
    let mut before_x: isize = 0;
    let mut before_y: isize = 0;
    let mut before_t: isize = 0;

    for vec in position {
        let sum: isize = (vec.1 - before_x).abs() + (vec.2 - before_y).abs();
        
        if sum > vec.0 - before_t || (sum - vec.0 + before_t) % 2 != 0 {
            flag = true;
            break;
        }

        before_x = vec.1;
        before_y = vec.2;
        before_t = vec.0
    }

    println!("{}", if flag { "No" } else { "Yes" });
}
