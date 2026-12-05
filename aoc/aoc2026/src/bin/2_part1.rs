use std::collections::BTreeMap;
use std::io::{BufWriter, prelude::*, stdin, stdout};
use std::str::FromStr;

/*
   Author: Koushik Sahu
   Created: 09:05:11 PM(21:05:11) IST(+05:30) 01-12-2026 Tue
*/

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


enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl Color {
    fn idx(&self) -> usize {
        match self {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5
        }
    }
}

fn solve<R: BufRead, W: Write>(
    sc: &mut Scanner<R>,
    wr: &mut W,
) -> Result<(), Box<dyn std::error::Error>> {
    let inp = sc.next::<String>().chars().collect::<Vec<char>>();

    // 012345012345012345...
    let mut dist = vec![vec![0; 6]; 6];
    for i in 0..6 {
        for j in 0..6 {
            let mut jj = j;
            if i >= j {
                jj += 6;
            }
            dist[i][j] = jj - i;
        }
    }
    let mp = BTreeMap::from([
        ('r', Color::Red),
        ('o', Color::Orange),
        ('y', Color::Yellow),
        ('g', Color::Green),
        ('b', Color::Blue),
        ('v', Color::Violet)
    ]);

    let mut ans = 0;
    for i in 0..inp.len() {
        let src = if i == 0 { &Color::Red } else { mp.get(&inp[i - 1]).expect("unexpected character in input") };
        let dest = mp.get(&inp[i]).expect("unexpected character in input");
        ans += dist[src.idx()][dest.idx()];
    }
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
