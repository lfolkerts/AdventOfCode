use std::fs;

#[derive(Debug)]
struct Range {
    start: u64,
    end: u64,
    slen: u8,
    elen: u8
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Read the file
    let content = fs::read_to_string("../files/day2.txt")?;
    let mut result = 0 ;
    // 2. Parse the complex string
    // We split by ',' first, then by '-' for each pair
    let ranges: Vec<Range> = content
        .split(',')
        .filter_map(|s| {
            let s = s.trim();
            if s.is_empty() { return None; }

            let parts: Vec<&str> = s.split('-').collect();
            if parts.len() == 2 {
                let mut start = parts[0].parse::<u64>().ok()?;
                let mut end = parts[1].parse::<u64>().ok()?;
                let mut slen = parts[0].len() as u8 ;
                let mut elen = parts[1].len() as u8 ;
                if slen % 2 == 1 { start = 10_u64.pow(slen as u32); slen+=1 ; }
                if elen % 2 == 1 { end = 10_u64.pow(elen as u32-1); elen -= 1 ; }
//                println!{"Range {}", Range { start, end, slen, elen });
                Some(Range { start, end, slen, elen })
            } else {
                None
            }
        })
        .collect();

    // 3. Process the data
    for r in &ranges {
        dbg!(r);
        if r.slen == r.elen
        {
            if r.slen % 2 == 1 { continue ; }
            let modulus: u64 = 10_u64.pow(r.slen as u32/2) ;
            let smod : u64 = r.start % modulus ;
            let sdiv : u64 = r.start / modulus ;
            let emod : u64 = r.end % modulus ;
            let ediv: u64 = r.end / modulus ;
            dbg!(modulus, smod, sdiv, emod, ediv) ;
            let mut last_repeat = 0 ;
            if smod <= sdiv && (emod >= sdiv || sdiv < ediv)
            {
                let repeat = sdiv*modulus + sdiv ;
                println!("A: Found {} in {}-{}", repeat, r.start, r.end) ;  
                result += repeat ; 
                last_repeat = repeat ;
            }
            for rep in sdiv+1..ediv
            {
                let repeat = rep*modulus + rep ;
                if last_repeat != repeat
                {
                    println!("B: Found {} in {}-{}", repeat, r.start, r.end) ;  
                    result += repeat ; 
                }
                last_repeat = repeat ;
            }
            if (smod <= ediv || sdiv < ediv)  && emod >= ediv
            {
                let repeat = ediv*modulus + ediv ;
                if last_repeat != repeat
                {
                    println!("C: Found {} in {}-{}", repeat, r.start, r.end) ;  
                    result += repeat ; 
                }
            }
         
        }
        else if r.start < r.end { println!("Cross Boundary S {} E {} ", r.start, r.end) ; }
        //if slen % 2 == 1 { r.start = 10.pow(slen+1) ; }
        //if elen % 2 == 1 { r.end = 10.pow(elen) -1  }
    }

    println!("Result {}", result);

    Ok(())
}
