use std::collections::BTreeMap;
use std::io::Error;
use std::io::{stdin, stdout, BufWriter, prelude::BufRead, prelude::Write};
use std::str;

/*
    Author: Koushik Sahu
    Created: 09:05:11 PM(21:05:11) IST(+05:30) 01-12-2026 Tue
*/

fn solve<R: BufRead, W: Write>(sc: &mut Scanner<R>, wr: &mut W) -> Result<(), Error> {
    let mut a = Vec::<i32>::new();
    while let Some(x) = sc.try_next() {
        let x = x.parse::<i32>();
        if let Ok(x) = x {
            a.push(x);
        } else {
            panic!("List contains values which are not numbers");
        }
    }
    let mut mp = BTreeMap::<i32, i32>::new();
    for &i in &a {
        mp.entry(i).and_modify(|x| *x += 1).or_insert(1);
    }
    assert!(mp.len() >= 3, "3 distinct elements do not exist in this list");
    let mut frqs = Vec::<(i32, i32)>::new();
    for (&k, &v) in &mp {
        frqs.push((k, v));
    }
    frqs.sort_by(|a, b| { a.1.cmp(&b.1) });
    let mut ans = 1;
    for i in 0..3 {
        ans *= frqs[i].0;
    }
    writeln!(wr, "{}", ans)?;
    Ok(())
}

#[macro_export]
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

struct Scanner<R> {
    reader: R,
    buf_str: Vec<u8>,
    buf_iter: str::SplitWhitespace<'static>,
}

#[allow(dead_code)]
impl<R: BufRead> Scanner<R> {
    fn new(reader: R) -> Self {
        Self {
            reader,
            buf_str: vec![],
            buf_iter: "".split_whitespace(),
        }
    }
    fn next<T: str::FromStr>(&mut self) -> T {
        loop {
            if let Some(token) = self.buf_iter.next() {
                return token.parse().ok().expect("Failed parse");
            }
            self.buf_str.clear();
            self.reader
                .read_until(b'\n', &mut self.buf_str)
                .expect("Failed read");
            self.buf_iter = unsafe {
                let slice = str::from_utf8_unchecked(&self.buf_str);
                std::mem::transmute(slice.split_whitespace())
            }
        }
    }
    fn try_next(&mut self) -> Option<String> {
        loop {
            self.buf_str.clear();
            let bytes_read = self
                .reader
                .read_until(b'\n', &mut self.buf_str)
                .expect("Failed read");
            if bytes_read == 0 {
                return None; // End of file reached
            }
            return unsafe { Some(str::from_utf8_unchecked(&self.buf_str).trim().to_owned()) };
        }
    }
}

fn main() -> Result<(), Error> {
    let (stdin, stdout) = (stdin(), stdout());
    let mut scan = Scanner::new(stdin.lock());
    let mut out = BufWriter::new(stdout.lock());
    #[allow(unused_variables)]
    let t: i32 = 1;
    //let t: i32 = scan.next(); 
    for _ in 0..t {
        solve(&mut scan, &mut out)?;
    }
    Ok(())
}
