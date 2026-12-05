// 14501번: 퇴사
// Silver 5
// 메모리: 3240KB, 시간: 2ms

use std::io::{self, Read}; 

fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();

    let mut input = buf.split_ascii_whitespace().map(|x| x.parse::<usize>().unwrap());
    let n = input.next().unwrap();
    let mut t: Vec<usize> = vec![0; n];
    let mut p: Vec<usize> = vec![0; n];

    for i in 0..n {
        t[i] = input.next().unwrap();
        p[i] = input.next().unwrap();
    }

    let mut dp: Vec<usize> = vec![0; n+1];
    for i in (0..n).rev() {
        dp[i] = dp[i+1];
        if t[i] + i <= n {
            dp[i] = dp[i].max(p[i] + dp[t[i] + i]);
        }
    }

    println!("{}", dp[0]);

}
