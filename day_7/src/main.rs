mod part_1;
mod part_2;
mod common;

fn main() {
    println!("Part 1:");
    println!("    test data:     {}", part_1::sol("data/example.txt"));
    println!("    instance data: {}", part_1::sol("data/data.txt"));

    println!("\nPart 2:");
    println!("    test data:     {}", part_2::sol("data/example.txt", "SHOVEL"));
    println!("    instance data: {}", part_2::sol("data/data.txt", "X"));
}
