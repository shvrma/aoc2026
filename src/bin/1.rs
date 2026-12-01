use std::{collections::BinaryHeap, io, iter};

#[derive(Debug, PartialEq, Eq)]
struct Entry {
    pub id: usize,
    pub count: u32,
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Implementation of first and second part of the question, resp.
        self.count.cmp(&other.count)
        // self.count.cmp(&other.count).reverse()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    while io::stdin().read_line(&mut input)? > 0 {}

    // Vec would be safer there but idc.
    let mut counts: [u32; 1000] = [0; 1000];

    let mut unique_ids = 0;
    for i in input.lines().map(|c| c.parse::<usize>().expect("a number")) {
        if counts[i] == 0 {
            unique_ids += 1;
        }

        counts[i] += 1;
    }

    let mut heap = BinaryHeap::with_capacity(unique_ids);
    let it = counts
        .into_iter()
        .enumerate()
        .map(|(id, count)| Entry { id, count })
        .filter(|&Entry { count, .. }| count != 0);
    heap.extend(it);

    let top_3 = iter::from_fn(|| heap.pop())
        .take(3)
        .map(|e| e.id)
        .collect::<Vec<_>>();

    println!("{:?}", top_3);

    println!("Product: {}", top_3.iter().product::<usize>());

    Ok(())
}
