// 4673번: 셀프 넘버
// Silver 5
// 메모리: 3240KB, 시간: 3ms

use std::io::{self, Write};
fn main() {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut is_self: [bool; 10001] = [true; 10001];

    for i in 1..=10000 {
        if is_self[i] {
            check_self(i, &mut is_self);
        }
    }

    for i in 1..=10000 {
        if is_self[i] {
            writeln!(out, "{}", i).unwrap();
        }
    }
}

fn check_self(n: usize, is_self: &mut [bool]) {
    let dn: usize = {
        let mut a = n;
        let mut ret = n;
        while a > 0 {
            ret += a%10;
            a /= 10;
        }
        ret
    };
    if dn <= 10000 {
        // println!("dn: {dn}");
        is_self[dn] = false;
        check_self(dn, is_self);
    }
}