// 1904번: 01타일
// Silver 3
// 메모리: 3240KB, 시간: 6ms

use std::io;

fn main() {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();
    let n = buf.trim().parse::<usize>().unwrap();

    // dp[i] = dp[i-1] + dp[i-2] : 직전이 1이면 i-1 까지 그대로, 직전이 00이면 i-2 까지 그대로
    // 직전 두 값만 알면 되므로 변수 두 개로 진행
    if n == 1 || n == 2 {
        println!("{n}");
        return;
    }
    let (mut first, mut second) = (1, 2);

    for _ in 3..=n {
        (first, second) = (second, (first + second) % 15746);
    }

    println!("{second}");
}