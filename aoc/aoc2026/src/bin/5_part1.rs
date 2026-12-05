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

fn execute(num: &mut i32, operations: &Vec<usize>, buttons: &Vec<Vec<char>>) {
    for &operation in operations.iter() {
        let btn = buttons[operation].clone();
        if btn[0] == 'o' && btn[1] == 'c' && btn[2] == 't' {
            *num = format!("{:o}", num).parse().expect("invalid octal");
        } else if btn[0] == 'b' && btn[1] == 'k' && btn[2] == 's' && btn[3] == 'p' {
            *num /= 10;
        } else if btn.len() == 1 {
            *num *= 10;
            *num += btn[0] as i32 - '0' as i32;
        } else if btn[0] == '*' {
            *num *= btn[1] as i32 - '0' as i32;
        } else if btn[0] == '/' {
            *num /= btn[1] as i32 - '0' as i32;
        } else {
            *num = num.to_string().replace(btn[0], &btn[3].to_string()).parse().expect("B value is invalid in A->B operation");
        }
    }
}

fn solve<R: BufRead, W: Write>(
    sc: &mut Scanner<R>,
    wr: &mut W,
) -> Result<(), Box<dyn std::error::Error>> {
    let inp = sc.next_line().expect("input file empty");
    let buttons = inp.split(' ').map(|x| {
        x.trim_matches(['[', ']']).chars().collect()
    }).collect::<Vec<Vec<char>>>();

    let n = buttons.len();
    let mut potential_nums = BTreeSet::<i32>::new();
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                let mut curr_display = 0;
                let operations = vec![i, j, k];
                execute(&mut curr_display, &operations, &buttons);
                potential_nums.insert(curr_display);
            }
        }
    }

    let mut ans = 0;
    for &x in &potential_nums {
        ans += x;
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
