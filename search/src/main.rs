use std::mem::swap;

#[derive(Debug)]
struct List {
    arr: Box<[i32]>,
    len: usize,
    capacity: usize,
}

impl List {
    fn new(capacity: usize) -> Self {
        List {
            arr: vec![0; capacity].into_boxed_slice(),
            len: 0,
            capacity,
        }
    }

    fn push(&mut self, item: i32) {
        if self.len >= self.capacity {
            let new_capacity = self.capacity * 2;
            let mut new_arr = vec![0; new_capacity].into_boxed_slice();
            for (i, ele) in self.arr.iter().enumerate() {
                new_arr[i] = *ele;
            }
            self.arr = new_arr;
            self.capacity = new_capacity;
        }

        self.arr[self.len] = item;
        self.len += 1;
    }

    fn get(&self, idx: usize) -> i32 {
        if idx >= self.len {
            return -1;
        }
        self.arr[idx]
    }

    fn linear_search(&self, value: i32) -> Option<usize> {
        for (idx, ele) in self.arr.iter().enumerate() {
            if *ele == value {
                return Some(idx);
            }
        }
        None
    }

    fn binary_search(&self, item: i32) -> Option<usize> {
        let mut lo = 0;
        let mut hi = self.len;
        let mut mid;

        while lo < hi {
            mid = lo + ((hi - lo) / 2);
            match self.arr[mid] {
                x if item < x => hi = mid,
                x if item > x => lo = mid + 1,
                _ => {
                    return Some(mid);
                }
            };
        }

        None
    }

    // fn bs(&self, lo: usize, hi: usize, item: i32) -> Option<usize> {}
    // if lo == hi {
    //     return if self.arr[lo] == item { Some(lo) } else { None };
    // }
    //
    // self.bs(lo, (hi - lo) / 2, item)
    //     .or(self.bs((hi - lo) / 2, hi, item))

    fn bubble_sort(&mut self) {
        for j in 0..self.len {
            for i in 0..(self.len - j) {
                if self.arr[i] > self.arr[i + 1] {
                    let temp = self.arr[i];
                    self.arr[i] = self.arr[i + 1];
                    self.arr[i + 1] = temp;
                }
            }
        }
    }
}

fn crystal_balls(arr: &[bool]) -> Option<usize> {
    let step = (arr.len() as f64).sqrt().floor() as usize;

    let mut lo = 0;
    let mut hi = step;

    loop {
        if lo > hi {
            return None;
        }
        if arr[hi] {
            break;
        }

        lo = hi;
        hi = hi + step;
    }

    for i in lo..hi {
        if arr[i] {
            return Some(i);
        }
    }

    unreachable!()
}

fn main() {
    // println!("Hello, world!");
    //
    // let mut l = List::new(10);
    // for _ in 0..1000 {
    //     l.push(rand::random_range(0..=100));
    // }
    //
    // println!("{:?}", l);
    // l.bubble_sort();
    // println!("{:?}", l);
    //
    // println!("{:?}", l);
    // println!("{:?}", l.binary_search(640));
    //
    let mut arr = vec![false; 985];

    for i in (arr.len() / 3)..arr.len() {
        arr[i] = true;
    }

    println!("{}, {:?}", arr.len() / 3, crystal_balls(&arr));
}
