// Thank you to Claude!
use proconio::input;

fn retrieve_range(s: &str, a: usize, b: usize) -> Option<&str> {
    s.get(a..a+b)
}

fn check(s: &str) -> Option<bool> {
    let mut error: bool = false;
    let mut count: usize = 0;
    
    while !error && count < s.len() {
        let first_second_third = retrieve_range(s, count, 3)?;

        match first_second_third {
            "mae" if retrieve_range(s, count, 5)? == "maerd" => { count += 5},
            "rem" if retrieve_range(s, count, 7)? == "remaerd" => { count += 7 },
            "esa" if retrieve_range(s, count, 5)? == "esare" => { count += 5},
            "res" if retrieve_range(s, count, 6)? == "resare" => { count += 6 },
            _ => error = true
        }
    }

    Some(error)
}

fn main() {
    input! {
        s: String
    }

    let error = check(&s.chars().rev().collect::<String>());

    println!("{}", if error.unwrap_or(true) { "NO" } else { "YES" });
}
