// 10815번: 숫자 카드
// Silver 5
// 메모리: 27172KB, 시간: 83ms

use std::io::{self, Read, Write};
fn main() {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();

    let mut input = buf
                                                .split_ascii_whitespace()
                                                .map(|x| x.parse::<i32>().unwrap());

    let n = input.next().unwrap();
    let mut ns: Vec<i32> = vec![];
    for _ in 0..n {
        ns.push(input.next().unwrap());
    }

    let m = input.next().unwrap();
    let mut ms: Vec<i32> = vec![];
    for _ in 0..m {
        ms.push(input.next().unwrap());
    }

    let mut ms = ms.iter().enumerate().collect::<Vec<(usize, &i32)>>();
    ns.sort_unstable();
    ms.sort_unstable_by(|a, b| a.1.cmp(b.1));

    let mut ans: Vec<usize> = vec![0; m as usize];
    let mut i: usize = 0;
    let mut j: usize = 0;
    loop {
        if let Some(a) = ns.get(i) && let Some(b) = ms.get(j) {
            if a > b.1 {
                j += 1;
            } else if b.1 > a{
                i += 1;
            } else {
                ans[b.0] = 1;
                j += 1;
            }
        } else {
            break;
        }
    }

    for a in ans.iter() {
        write!(out, "{} ", a).unwrap();
    }
    writeln!(out, "").unwrap();
}
