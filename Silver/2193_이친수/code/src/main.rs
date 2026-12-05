// 2193번: 이친수
// Silver 3
// 메모리: 3240KB, 시간: 2ms

use std::io;

fn main() {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();
    let n = buf.trim().parse::<usize>().unwrap();

    let mut dp: [[usize; 91]; 2] = [[0; 91]; 2];

    dp[1][1] = 1;
    for i in 2..=n {
        dp[0][i] = dp[0][i-1] + dp[1][i-1];
        dp[1][i] = dp[0][i-1];
    }

    println!("{}", dp[0][n] + dp[1][n]);
}
