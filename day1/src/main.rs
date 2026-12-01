use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let input_file = File::open("src/input.txt")?;
    let reader = BufReader::new(input_file);

    let mut ids: HashMap<i32, i32> = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let id: i32 = line.parse().unwrap();

        ids.entry(id).and_modify(|count| *count += 1).or_insert(1);
    }

    let mut sorted_ids: Vec<_> = ids.iter().collect();
    sorted_ids.sort_by_key(|a| a.1);

    let highest_vec_slice = &sorted_ids[sorted_ids.len()-3..sorted_ids.len()];
    let product_of_highest: i32 = highest_vec_slice.iter().map(|&(a, _)| a).product();
    println!("Product of highest three: {product_of_highest}");

    let lowest_vec_slice = &sorted_ids[0..3];
    let product_of_lowest: i32 = lowest_vec_slice.iter().map(|&(a, _)| a).product();
    println!("Product of lowest three: {product_of_lowest}");

    Ok(())
}
