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
                Some(Range { start, end, slen, elen })
            } else {
                None
            }
        })
        .collect();

    // 3. Process the data
    for r in &ranges {
        dbg!(r);
        for n in  r.start..r.end+1
        {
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
                    dbg!(n, p.0, q.0);
                }
                if b_repeat
                {
                    println!("B: Found {} in {}-{}", n, r.start, r.end) ;  
                    result += n ;
                    break ;
                }
            }
       }
    }

    println!("Result {}", result);

    Ok(())
}
