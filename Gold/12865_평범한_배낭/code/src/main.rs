// 12865번: 평범한 배낭
// Gold 5
// 메모리: 4024KB, 시간: 15ms 

use std::io::{self, Read};

fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();

    let mut input = buf.split_ascii_whitespace().map(|x| x.parse::<usize>().unwrap());
    let (n, k) = (input.next().unwrap(), input.next().unwrap());

    let mut ws: Vec<usize> = vec![0; n];
    let mut vs: Vec<usize> = vec![0; n];
    for i in 0..n {
        ws[i] = input.next().unwrap();
        vs[i] = input.next().unwrap();
    }

    let mut dp: Vec<usize> = vec![0; k+1];
    for i in 0..n {
        let w = ws[i];
        let v = vs[i];
        for j in (w..=k).rev() {
            dp[j] = dp[j].max(dp[j-w] + v);
        }
    }

    println!("{}", dp[k]);
}