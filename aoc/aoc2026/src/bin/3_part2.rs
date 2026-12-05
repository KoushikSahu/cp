use std::collections::BTreeSet;
use std::io::{BufWriter, prelude::*, stdin, stdout};
use std::str::FromStr;

/*
   Author: Koushik Sahu
   Created: 09:05:11 PM(21:05:11) IST(+05:30) 01-12-2026 Tue
*/

#[allow(unused_macros)]
macro_rules! dbg{
   ($($a:expr),*) => {
      #[cfg(debug_assertions)]
      eprintln!(
         concat!("{}:{}:{}: ",$(stringify!($a), " = {:?}, "),*),
         file!(), line!(), column!(), $($a),*
         );
      #[cfg(not(debug_assertions))]
      {};
   }
}

fn solve<R: BufRead, W: Write>(
    sc: &mut Scanner<R>,
    wr: &mut W,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut inp = Vec::<Vec<char>>::new();
    while let Some(s) = sc.next_line() {
        inp.push(s.chars().collect::<Vec<char>>());
    }

    let (n, m) = (inp.len(), inp[0].len());

    let mut hashes = Vec::<(i32, i32)>::new();
    for i in 0..n {
        for j in 0..m {
            if inp[i][j] == '#' {
                hashes.push((i as i32, j as i32));
            }
        }
    }

    let mut hs = BTreeSet::<(i32, i32)>::new();
    for &h in &hashes {
        hs.insert(h);
    }

    let l = hashes.len();
    let mut ans = 0;
    for i in 0..l {
        for j in i + 1..l {
            let (xi, yi) = hashes[i];
            let (xj, yj) = hashes[j];
            let (dx, dy) = (xj - xi, yj - yi);
            for (px, py) in [(-dy, dx), (dy, -dx)] {
                if hs.contains(&(xi + px, yi + py)) && hs.contains(&(xj + px, yj + py)) {
                    ans += 1;
                }
            }
        }
    }
    ans /= 4;

    writeln!(wr, "{}", ans)?;
    Ok(())
}

struct Scanner<R> {
    reader: R,
    buf_str: Vec<u8>,
    pos: usize,
}

#[allow(dead_code)]
impl<R: BufRead> Scanner<R> {
    fn new(reader: R) -> Self {
        Self {
            reader,
            buf_str: vec![],
            pos: 0,
        }
    }
    fn next<T: FromStr>(&mut self) -> T {
        loop {
            while self.pos < self.buf_str.len() {
                if self.buf_str[self.pos].is_ascii_whitespace() {
                    self.pos += 1;
                    continue;
                }
                let start = self.pos;
                while self.pos < self.buf_str.len() && !self.buf_str[self.pos].is_ascii_whitespace()
                {
                    self.pos += 1;
                }
                let tok = std::str::from_utf8(&self.buf_str[start..self.pos]).expect("not utf-8");
                return tok.parse().ok().expect("Failed parse");
            }
            self.buf_str.clear();
            self.pos = 0;
            let n = self
                .reader
                .read_until(b'\n', &mut self.buf_str)
                .expect("Failed read");
            if n == 0 {
                panic!("unexpected end of input");
            }
        }
    }
    fn next_line(&mut self) -> Option<String> {
        self.buf_str.clear();
        self.pos = 0;
        let n = self
            .reader
            .read_until(b'\n', &mut self.buf_str)
            .expect("Failed read");
        if n == 0 {
            return None;
        }
        while self.buf_str.last() == Some(&b'\n') || self.buf_str.last() == Some(&b'\r') {
            self.buf_str.pop();
        }
        self.pos = self.buf_str.len();
        Some(String::from_utf8_lossy(&self.buf_str).into_owned())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (stdin, stdout) = (stdin(), stdout());
    let mut scan = Scanner::new(stdin.lock());
    let mut out = BufWriter::new(stdout.lock());
    let t: i32 = 1;
    //let t: i32 = scan.next();
    for _ in 0..t {
        solve(&mut scan, &mut out)?;
    }
    Ok(())
}
