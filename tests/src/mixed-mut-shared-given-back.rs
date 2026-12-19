//@ [!lean] skip
#![feature(register_tool)]
#![register_tool(verify)]
//! A result or input mixing `&'a mut` borrows with values which only hold
//! shared `'a` borrows and are left symbolic (e.g., `Option<&'a u8>`): the
//! backward function only gives back what is below the `&'a mut`, so the
//! caller must give back (and the callee return) only that, not the whole
//! tuple. The expected values come from a native run.

pub fn ret_none<'a>(y: &'a mut u32) -> (&'a mut u32, Option<&'a u8>) {
    (y, None)
}

pub fn use_ret_none(a: u32) -> u32 {
    let mut q = a;
    let (r, o) = ret_none(&mut q);
    *r += 1;
    let _ = o;
    q
}

/// Two regions, the shared borrows below a `Box` and an ADT
pub struct AR<T>(pub T);
pub fn two_regions<'a, 'b>(y: &'b mut u32) -> (&'a mut u32, Option<Box<&AR<&'a &'b u8>>>) {
    (y, None)
}

pub fn use_two_regions(a: u32) -> u32 {
    let mut q = a;
    let r = two_regions(&mut q).0;
    *r += 2;
    q
}

/// The same shape as an input
pub fn take_pair<'a>(x: (&'a mut u32, Option<&'a u8>)) -> u32 {
    *x.0 += 1;
    match x.1 {
        Some(v) => *v as u32,
        None => 7,
    }
}

pub fn use_take_pair(a: u32, o: Option<&u8>) -> (u32, u32) {
    let mut q = a;
    let r = take_pair((&mut q, o));
    (q, r)
}

/// Permuted, with shared borrows coming from the inputs
pub fn permute<'a>(
    z: Option<&'a u8>,
    y: &'a mut u32,
    w: Option<&'a u16>,
) -> (Option<&'a u16>, &'a mut u32, Option<&'a u8>) {
    (w, y, z)
}

pub fn use_permute(a: u32, b: u8, c: u16) -> (u32, u32) {
    let mut q = a;
    let (w, r, z) = permute(Some(&b), &mut q, Some(&c));
    *r += 3;
    let s = match z {
        Some(v) => *v as u32,
        None => 0,
    } + match w {
        Some(v) => *v as u32,
        None => 0,
    };
    (q, s)
}

/// In a loop
pub fn permute_loop(a: u32, n: u32) -> u32 {
    let mut q = a;
    let mut i = 0;
    while i < n {
        let (_, r, _) = permute(None, &mut q, None);
        *r += 2;
        i += 1;
    }
    q
}

/// Below a box, and next to an `Option<&'a mut u32>` (which is given back)
pub fn boxed<'a>(y: &'a mut u32, z: &'a u8) -> (Box<Option<&'a u8>>, &'a mut u32) {
    (Box::new(Some(z)), y)
}

pub fn use_boxed(a: u32) -> u32 {
    let mut q = a;
    let (o, r) = boxed(&mut q, &5);
    *r += match *o {
        Some(v) => *v as u32,
        None => 0,
    };
    q
}

pub fn mixed<'a>(
    y: &'a mut u32,
    z: &'a mut u32,
) -> (Option<&'a mut u32>, &'a mut u32, Option<&'a u8>) {
    (Some(y), z, None)
}

pub fn use_mixed(a: u32, b: u32) -> (u32, u32) {
    let mut q = a;
    let mut s = b;
    let (o, r, _) = mixed(&mut q, &mut s);
    *r += 1;
    if let Some(x) = o {
        *x += 10;
    }
    (q, s)
}

/// Through a join and across a loop
pub fn ret_some<'a>(y: &'a mut u32, z: &'a u8) -> (&'a mut u32, Option<&'a u8>) {
    (y, Some(z))
}

pub fn join_pair(a: u32, b: u32, c: bool) -> (u32, u32) {
    let mut q = a;
    let mut s = b;
    let k = 4u8;
    let p = if c {
        ret_some(&mut q, &k)
    } else {
        ret_some(&mut s, &k)
    };
    *p.0 += 1;
    let x = match p.1 {
        Some(v) => *v as u32,
        None => 0,
    };
    (q + x, s)
}

pub fn loop_pair(a: u32, n: u32) -> u32 {
    let mut q = a;
    let k = 3u8;
    let p = ret_some(&mut q, &k);
    let mut i = 0;
    while i < n {
        *p.0 += match p.1 {
            Some(v) => *v as u32,
            None => 0,
        };
        i += 1;
    }
    q
}

#[verify::test]
fn test_ret_none() {
    assert!(use_ret_none(3) == 4);
}

#[verify::test]
fn test_two_regions() {
    assert!(use_two_regions(3) == 5);
}

#[verify::test]
fn test_take_pair() {
    let (q, r) = use_take_pair(3, None);
    assert!(q == 4 && r == 7);
    let (q, r) = use_take_pair(3, Some(&9));
    assert!(q == 4 && r == 9);
}

#[verify::test]
fn test_permute() {
    let (q, s) = use_permute(10, 4, 300);
    assert!(q == 13 && s == 304);
}

#[verify::test]
fn test_permute_loop() {
    assert!(permute_loop(1, 5) == 11);
}

#[verify::test]
fn test_boxed() {
    assert!(use_boxed(1) == 6);
}

#[verify::test]
fn test_mixed() {
    let (q, s) = use_mixed(1, 2);
    assert!(q == 11 && s == 3);
}

#[verify::test]
fn test_join_pair() {
    let (q, s) = join_pair(1, 2, true);
    assert!(q == 6 && s == 2);
    let (q, s) = join_pair(1, 2, false);
    assert!(q == 5 && s == 3);
}

#[verify::test]
fn test_loop_pair() {
    assert!(loop_pair(1, 3) == 10);
}
