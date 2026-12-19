// A bounded prefix-tree interpreter. The inputs are inert ASCII trees.
fn op(c: u8) -> bool { c == b'+' || c == b'*' }

fn trees(depth: usize) -> Vec<Vec<u8>> {
    let mut out = vec![vec![b'x'], vec![b'1'], vec![b'2']];
    if depth != 0 {
        let sub = trees(depth - 1);
        for c in b"+*" {
            for a in &sub {
                for b in &sub {
                    let mut t = vec![*c];
                    t.extend(a);
                    t.extend(b);
                    out.push(t);
                }
            }
        }
    }
    out.sort();
    out
}

fn run(t: &[u8], x: i64, i: usize) -> (i64, usize) {
    let c = t[i];
    if !op(c) {
        return (if c == b'x' {x} else {i64::from(c-b'0')}, i+1);
    }
    let (a,j) = run(t,x,i+1);
    let (b,end) = run(t,x,j);
    (if c == b'+' {a+b} else {a*b}, end)
}

fn stop(t: &[u8], mut start: usize) -> usize {
    let mut need = 1;
    while need != 0 {
        need += if op(t[start]) {1} else {-1};
        start += 1;
    }
    start
}

fn cross(a: &[u8], i: usize, b: &[u8], j: usize) -> Vec<u8> {
    [&a[..i], &b[j..stop(b,j)], &a[stop(a,i)..]].concat()
}

fn oracle(t: &[u8]) -> Vec<i64> {
    let mut stack = Vec::<Vec<i64>>::new();
    for &c in t.iter().rev() {
        let mut p = vec![0;t.len().max(2)];
        if op(c) {
            let a = stack.pop().unwrap();
            let b = stack.pop().unwrap();
            if c == b'+' {
                for i in 0..t.len() { p[i] = a[i]+b[i]; }
            } else {
                for (i,&u) in a.iter().enumerate() {
                    for (j,&v) in b.iter().take(p.len()-i).enumerate() {
                        p[i+j] += u*v;
                    }
                }
            }
        } else if c == b'x' {
            p[1] = 1;
        } else { p[0] = i64::from(c-b'0'); }
        stack.push(p);
    }
    assert_eq!(stack.len(),1);
    stack.pop().unwrap()
}

fn value(p: &[i64], x: i64) -> i64 {
    p.iter().rev().fold(0, |v,c| v*x+c)
}

fn main() {
    let fits = -2..=2;
    let all = trees(2);
    let mut chosen = Vec::new();
    for t in &all {
        let p = oracle(t);
        let pred: Vec<_> = fits.clone().map(|x| run(t,x,0).0).collect();
        assert_eq!(pred, fits.clone().map(|x| value(&p,x)).collect::<Vec<_>>());
        if pred == fits.clone().map(|x| x*x+x).collect::<Vec<_>>() {
            assert_eq!(&p[..3], &[0,1,1]);
            assert!(p[3..].iter().all(|&v| v==0));
            chosen.push(t);
        }
    }
    let small = trees(1);
    let mut checks = 0;
    for a in &small {
        for b in &small {
            for i in 0..a.len() {
                for j in 0..b.len() {
                    let c = cross(a,i,b,j);
                    let p = oracle(&c);
                    for x in fits.clone() {
                        assert_eq!(run(&c,x,0),(value(&p,x),c.len()));
                    }
                    checks += 1;
                }
            }
        }
    }
    println!("depth-2 candidates: {}; exact matches: {}; first: {}", all.len(), chosen.len(), std::str::from_utf8(chosen[0]).unwrap());
    println!("crossover fixtures: {checks}; checked inputs per fixture: 5");
}
