use proconio::input;

fn try_10(a: u8, b: u8, c: u8, x: u16, way: &mut usize) {
    let mut a: u16 = a as u16;
    if a * 10 > x {
        a = x / 10;
    }
    for i in (0..=a).rev() {
        let t = x - i * 10;
        if t == 0 {
            *way += 1;
            continue;
        }
        try_2(b, c, t, way);
    }
}

fn try_2(b: u8, c: u8, x: u16, way: &mut usize) {
    let mut b: u16 = b as u16;
    if b * 2 > x {
        b = x / 2;
    }

    for i in (0..=b).rev() {
        let t = x - i * 2;
        if t == 0 {
            *way += 1;
            continue;
        }
        if c as u16 >= t {
            *way += 1
        }
    }
}

fn main() {
    input! {
        a: u8,
        b: u8,
        c: u8,
        x: u16,
    }

    let x = x / 50;
    let mut way = 0;

    try_10(a, b, c, x, &mut way);

    println!("{way}");
}
