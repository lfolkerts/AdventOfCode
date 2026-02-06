use std::fs::File;
use std::io::{BufRead, BufReader};


fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Read the file into a String
    // let content = fs::read_to_string("input.txt")?;
    let file = File::open("../files/day1.txt")?;
    let reader = BufReader::new(file);
    let mut pos : i16 = 50 ;
    let mut zeros : u16 = 0 ;
    // 2. Iterate over each line
   // for line in content.lines() {
    for line in reader.lines() {
        let line = line?;
        // Skip empty lines to avoid panics
        let line = line.trim();
        if line.is_empty() { continue; }

        // 3. Extract the first character and the remaining string
        let (letter, number_str) = line.split_at(1);

        // 4. Parse the number part into an integer (e.g., i32 or u32)
        let turns : u16 = match number_str.parse::<i16>() {
            Ok(num) => {
                match letter {
                    "R" => {pos += num ; pos.unsigned_abs()/100}
                    "L" => { if pos==0 {pos += 100} ; pos -= num+100 ; pos.unsigned_abs()/100}
                    _   => {eprintln!("Line : Unknown command '{}'", letter); 0 },
                }
            }
            Err(e) => {
                eprintln!("Failed to parse number on line '{}': {}", line, e);
                0
            }
        };
        pos += 10000 ;
        pos %= 100 ;
        zeros += turns ;
        
    }
    println!("Number of zeros: {}", zeros); 

    Ok(())
}
