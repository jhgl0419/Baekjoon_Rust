// 1193번: 분수찾기
// Silver 5
// 메모리: 3244KB, 시간: 1ms

use std::io::{self, Write};

fn main() {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();
    let input = buf.trim().parse::<usize>().unwrap();

    let mut prev_cnt = 0;
    for i in 2..4500 {
        let cnt = i * (i-1) / 2;
        if input <= cnt {
            if i % 2 != 0 {
                // odd: +/-
                let num_part = (input - prev_cnt).to_string();
                let denom_part = (i - (input - prev_cnt)).to_string();
                writeln!(out, "{}/{}", num_part, denom_part).unwrap();
            } else {
                // even: -/+
                let num_part = (i - (input - prev_cnt)).to_string();
                let denom_part = (input - prev_cnt).to_string();
                writeln!(out, "{}/{}", num_part, denom_part).unwrap();
            }
            break;
        }
        prev_cnt = cnt;
    }


}
