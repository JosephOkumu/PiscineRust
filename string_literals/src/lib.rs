pub fn is_empty(v: &str) -> bool {
    v.len() == 0
}

pub fn is_ascii(v: &str) -> bool {
    v.chars().all(|c| c.is_ascii())
}

pub fn contains(v: &str, pat: &str) -> bool {
    v.windows(pat.len()).any(|window| window == pat)
}

pub fn split_at(v: &str, index: usize) -> (&str, &str) {
    if index <= v.len() {
        (&v[..index], &v[index..])
    } else {
        (v, "")
    }
}

pub fn find(v: &str, pat: char) -> usize {
    v.chars().position(|c| c == pat).unwrap_or(v.len())
}