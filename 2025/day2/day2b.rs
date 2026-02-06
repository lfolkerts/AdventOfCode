use std::fs;

#[derive(Debug)]
struct Range {
    start: u64,
    end: u64,
    slen: u8,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Read the file
    let content = fs::read_to_string("../files/day2.txt")?;
    let mut result = 0 ;
    // 2. Parse the complex string
    // We split by ',' first, then by '-' for each pair
    let ranges: Vec<Range> = content
        .split(',')
        .flat_map(|s| {
            let s = s.trim();
            if s.is_empty() { return Vec::new(); }

            let parts: Vec<&str> = s.split('-').collect();
            if parts.len() == 2 {
                let mut start = match parts[0].parse::<u64>() {
                    Ok(n) => n,
                    Err(_) => return Vec::new(),
                };
                let end = match parts[1].parse::<u64>() {
                    Ok(n) => n,
                    Err(_) => return Vec::new(),
                };
                let mut slen = parts[0].len() as u8 ;
                let mut elen = parts[1].len() as u8 ;
                //subdivide ranges based on length
                let mut subranges = Vec::new();
                while slen != elen
                {
                    let tmpend =  10_u64.pow(slen as u32)-1 ;
                    subranges.push(Range { start, end:tmpend, slen});
                    start = 10_u64.pow(slen as u32) ;
                    slen += 1 ;
                }
                subranges.push(Range { start, end, slen}); 
                subranges
            }else { 
                Vec::new()
            }
        })
        .collect();

    // 3. Process the data
    for r in &ranges {
        dbg!(r);
        //let fact = get_factors(r.slen);
        // si is the number of slices/partitions
        for si in 2..r.slen+1
        {
            if r.slen % si != 0 { continue ; }
            let modulus: u64 = 10_u64.pow((r.slen/si) as u32) ;
            let sdiv : u64 = r.start / modulus.pow((si-1) as u32) ;
            let ediv : u64 = r.end / modulus.pow((si-1) as u32) ;
            dbg!(r.slen, si, modulus, sdiv, ediv) ;
            for divi in sdiv..ediv+1 
            {
                if repeat_duplicate(divi)
                {
                    println!("Duplicate {} {}", divi, sdiv);
                    continue ;
                }
                dbg!(divi) ;
                let mut repeat = 0_u64 ;
                for ri in 0..si
                {
                    repeat *= modulus ;
                    repeat += divi ;
                }
                if repeat >= r.start && repeat <= r.end
                {
                    println!("Found {} in Range {}-{}", repeat, r.start, r.end) ;
                    result += repeat ;
                }
            }
        }
    }

    println!("Result {}", result);

    Ok(())
}

// This checks if a number has repeating digits.
// It is used to remove duplicate numbers
// if the string can be broken into smaller repeating pieces, than it would count twice
// e.g. 111111 can be 1 1 1 1 1 1, 11 11 11 or 111 111; 
// this function will return true for 2nd two cases since 11 and 111 have repeating digits
fn repeat_duplicate(n:u64) -> bool
{
    //code taken from day2b_dummy
    let s = n.to_string() ;
    for si in 2..s.len()+1
    { 
        if s.len() % si != 0 { continue ; }
        let mut b_repeat = true ;
        let p = s.split_at(s.len() / si);
        let mut q = s.split_at(s.len()/si) ;
        for pi in 1..si
        {
            q = q.1.split_at(s.len()/si) ;
            if p.0 != q.0
            {
                b_repeat = false ;
                break ;
            }
        }
        if b_repeat == true { return true ; }
    }
    return false
    
}

fn get_factors(n: u64) -> Vec<u64> {
    let mut factors = Vec::new();
    // We only need to check up to the square root of n for one of the factor pairs.
    for i in 1..=((n as f64).sqrt() as u64) {
        if n % i == 0 {
            factors.push(i);
            // If the factors are not the same (e.g. not the square root), add the other pair.
            if i * i != n {
                factors.push(n / i);
            }
        }
    }
    factors.sort(); // Sort the factors for a clean, ordered list.
    factors
}
