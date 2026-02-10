use std::fs::File;
use std::io::{BufRead, BufReader};


fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Read the file into a String
    // let content = fs::read_to_string("input.txt")?;
    let file = File::open("../files/day3.txt")?;
    let reader = BufReader::new(file);
    let mut result : u16 = 0 ;
    // 2. Iterate over each line
   // for line in content.lines() {
    for line in reader.lines() {
        let line = line?;
        // Skip empty lines to avoid panics
        let line = line.trim();
        if line.is_empty() { continue; }

       //let num:u256 = match line.chars().rev().collect::<String>().parse()::<u256>() {
       let mut max1 = 0_u8 ;
       let mut max2 = 0_u8 ;
 
       let digits : Vec<u8> = line.chars().filter_map( |c| c.to_digit(10)).map(|d| d as u8).collect() ;
       for num in digits.iter().take(digits.len() - 1).copied()
       {

            if num > max1 
            {
                max1 = num  ;
                max2 = 0 ;
            }
            else if num > max2
            {
                max2 = num ;
            }
        }
        let num = digits.last().copied().expect("Bad result") ;
        if num > max2
        {
            max2 = num ;
        }
 
        let jolts = (max1*10 + max2) as u16;
        println!("Line {} Jolts {}", line, jolts) ;
        result += jolts ;
    }
    println!("Total Power: {}", result); 

    Ok(())
}
