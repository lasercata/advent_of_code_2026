use std::collections::HashMap;

mod part_1;
mod part_2;
mod common;

fn main() {
    println!("Part 1:");
    println!("    test data:     {}", part_1::sol("data/example.txt"));
    println!("    instance data: {}", part_1::sol("data/data.txt"));

    println!("\nPart 2:");

    let example_anchor = HashMap::from([
        (1, (11, 20)),
        (2, (10, 22)),
        (3, (12, 20)),
    ]);
    let data_anchor = HashMap::from([
        (1, (47, 30)),
        (2, (29, 59)),
        (3, (56, 35)),
    ]);

    println!("    test data:     {}", part_2::sol("data/example.txt", example_anchor, 7, (10, 20)));
    println!("    instance data: {}", part_2::sol("data/data.txt", data_anchor, 2026, (20, 26)));
}
