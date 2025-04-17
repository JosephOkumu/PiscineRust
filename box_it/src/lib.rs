pub fn transform_and_save_on_heap(s: String) -> Box<Vec<u32>> {
    let numbers: Vec<u32> = s
        .split_whitespace()
        .map(|num| {
            if num.ends_with('k') {
                // Remove 'k' and parse the number, then multiply by 1000
                num.trim_end_matches('k')
                    .parse::<f32>()
                    .map(|n| (n * 1000.0) as u32)
                    .unwrap_or(0)
            } else {
                // Parse number directly
                num.parse::<u32>().unwrap_or(0)
            }
        })
        .collect();
    
    Box::new(numbers)
}

pub fn take_value_ownership(a: Box<Vec<u32>>) -> Vec<u32> {
    *a
}