// 1135번: 뉴스 전하기
// Gold 2
// 메모리: 3252KB, 시간: 2ms

use std::{io::{self, Read, Write}, vec};

fn main() {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();

    let mut input = buf.split_ascii_whitespace().map(|x| x.parse::<i32>().unwrap());
    let _n: i32 = input.next().unwrap();
    
    let mut my_juniors: Vec<Vec<usize>> = vec![vec![]; 51];
    for (a, b) in input.enumerate() {
        if b != -1 {
            my_juniors[b as usize].push(a);
        }
    }

    writeln!(out, "{}" , get_max(&0, &my_juniors)).unwrap();
}

fn get_max(me: &usize, my_juniors: &Vec<Vec<usize>>) -> usize {
    let mut times = my_juniors[*me]
                .iter()
                .map(|x| get_max(x, my_juniors)).collect::<Vec<usize>>();
    
    times.sort_unstable_by(|a, b| b.cmp(a));
    
    times
        .iter()
        .enumerate()
        .map(|(i, t)| i + *t + 1)
        .max()
        .unwrap_or(0)
}
