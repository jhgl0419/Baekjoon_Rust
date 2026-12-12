// 1010번: 다리 놓기
// Silver 5 
// 메모리: 3256KB, 시간: 1ms

use std::io::{self, Read, Write};

fn main() {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();

    let mut input = buf.split_ascii_whitespace().map(|x| x.parse::<usize>().unwrap());

    let t = input.next().unwrap();

    let mut memo: Vec<Vec<Option<usize>>> = vec![vec![None; 30]; 30];
    for i in 1..30 {
        for j in i..30 {
            cnt(i, j, &mut memo);
        }
    }
    
    for _ in 0..t {
        let (n,m) = (input.next().unwrap(), input.next().unwrap());

        writeln!(out, "{}", memo[n][m].unwrap()).unwrap();
    }
}

fn cnt(i: usize, j: usize, memo: &mut [Vec<Option<usize>>]) {
    if memo[i][j].is_some() {
        return;
    } else if i == j {
        memo[i][j] = Some(1);
    } else if i == 1 {
        memo[i][j] = Some(j);
    } else {
        cnt(i-1, j-1, memo);
        cnt(i, j-1, memo);

        memo[i][j] = Some(memo[i-1][j-1].unwrap() + memo[i][j-1].unwrap());
    }
}