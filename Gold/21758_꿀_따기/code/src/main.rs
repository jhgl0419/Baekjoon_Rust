// 21758번: 꿀 따기
// Gold 5
// 메모리: 5836KB, 시간 4ms: 

use std::io::{self, Read};

fn main() {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf).unwrap();
    let mut input = buf.split_ascii_whitespace().map(|x| x.parse::<usize>().unwrap());

    let n = input.next().unwrap();
    let mut honey: Vec<usize> = vec![0; n+1];
    let mut part_sum: Vec<usize> = vec![0; n+1];
    for i in 1..=n {
        honey[i] = input.next().unwrap();
        part_sum[i] = part_sum[i-1] + honey[i];
    }

    // case 1: Bee(leftmost) Bee honey(rightmost)
    // case 2: honey(leftmost) Bee Bee(rightmost)
    // case 3: Bee(leftmost) honey Bee(rightmost)
    let mut max: usize = 0;
    let c1 = part_sum[n] * 2 - honey[1];
    let c2: usize = part_sum[n] - honey[n];
    let c3 = part_sum[n] - honey[1] - honey[n];
    for i in 2..n {
        max = max
            .max(c1 - part_sum[i] - honey[i])
            .max(c2 + part_sum[i-1] - honey[i])
            .max(c3 + honey[i]);
    }

    println!("{}", max.max(max.max(max)));
}
