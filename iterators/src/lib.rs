pub fn collatz(n: u64) -> u64 {
    if n == 0 {
        panic!("Input must be positive");
    }

    let mut steps = 0;
    let mut current = n;

    while current != 1 {
        current = if current % 2 == 0 {
            current / 2
        } else {
            current * 3 + 1
        };
        steps += 1;
    }

    steps
}