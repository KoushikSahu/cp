use std::collections::{BTreeMap};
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

fn solve<R: BufRead, W: Write>(
    sc: &mut Scanner<R>,
    wr: &mut W,
) -> Result<(), Box<dyn std::error::Error>> {
    let inp = sc.next::<String>().chars().collect::<Vec<char>>();

    let idx = BTreeMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);
    let char_dist_ord = vec![
        vec!['r', 'v', 'b', 'g', 'y', 'o'],
        vec!['o', 'r', 'v', 'b', 'g', 'y'],
        vec!['y', 'o', 'r', 'v', 'b', 'g'],
        vec!['g', 'y', 'o', 'r', 'v', 'b'],
        vec!['b', 'g', 'y', 'o', 'r', 'v'],
        vec!['v', 'b', 'g', 'y', 'o', 'r']
    ];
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

    let mut frq = BTreeMap::<char, usize>::new();
    for &i in &inp {
        frq.entry(i).and_modify(|x| *x += 1).or_insert(1);
    }
    let mut last_chr = 'r';
    let mut lft = inp.len();
    let mut ans = 0;

    while lft > 0 {
        for &c in &char_dist_ord[idx[&last_chr]] {
            if let Some(f) = frq.get(&c) {
                if *f > 0 {
                    ans += dist[idx[&last_chr]][idx[&c]];
                    last_chr = c;
                    frq.entry(c).and_modify(|x| *x -= 1);
                    break;
                }
            }
        }
        lft -= 1;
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
