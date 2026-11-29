// 2437번: 저울
// Gold 2
// 메모리: 3248KB, 시간: 1ms 

use std::io::{self, Read};

fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();

    let mut input = buf.split_ascii_whitespace().map(|x| x.parse::<usize>().unwrap());
    let _n = input.next().unwrap();
    let mut v = input.collect::<Vec<usize>>();
    v.sort();

    let mut s: usize = 0;
    for num in v.iter() {
        if *num <= s+1 {
            s += *num;
        } else {
            break;
        }
    }

    println!("{}", s+1);
}
