use std::fs::File;
use std::io::{BufRead, BufReader};


fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Read the file into a String
    // let content = fs::read_to_string("input.txt")?;
    let file = File::open("../files/day3.txt")?;
    let reader = BufReader::new(file);
    let mut result : u64 = 0 ;
    // 2. Iterate over each line
   // for line in content.lines() {
    for line in reader.lines() {
        let line = line?;
        // Skip empty lines to avoid panics
        let line = line.trim();
        if line.is_empty() { continue; }

       let mut max = [0u8; 12]; 
 
       let digits : Vec<u8> = line.chars().filter_map( |c| c.to_digit(10)).map(|d| d as u8).collect() ;
       for (ni, num) in digits.iter().enumerate()
       {
            let lastdigits = if digits.len() - ni > 12 {0} else {12 - (digits.len() - ni)} ;
            //println!("LD {} N {}", lastdigits, num) ;
            for mi in lastdigits..12
            {
                if *num > max[mi]
                { 
                    max[mi] = *num ; 
                    max[mi + 1..].fill(0); 
                    //println!("Mi {} Max{} ", mi, max[mi]) ;
                    break ;
                }
            }
       }

        let jolts : u64 = max.iter().fold(0u64, |acc, &digit| acc * 10 + digit as u64);
        println!("Line {} Jolts {}", line, jolts) ;
        result += jolts ;
    }
    println!("Total Power: {}", result); 

    Ok(())
}
