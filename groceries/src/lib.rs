// src/lib.rs

pub fn insert(vec: &mut Vec<String>, val: String) {
    vec.push(val);
}

pub fn at_index(slice: &[String], index: usize) -> &str {
    &slice[index]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert() {
        let mut groceries = vec![
            "yogurt".to_string(),
            "panettone".to_string(),
            "bread".to_string(),
            "cheese".to_string(),
        ];
        insert(&mut groceries, String::from("nuts"));
        assert_eq!(
            groceries,
            vec![
                "yogurt".to_string(),
                "panettone".to_string(),
                "bread".to_string(),
                "cheese".to_string(),
                "nuts".to_string()
            ]
        );
    }

    #[test]
    fn test_at_index() {
        let groceries = vec![
            "yogurt".to_string(),
            "panettone".to_string(),
            "bread".to_string(),
            "cheese".to_string(),
        ];
        assert_eq!(at_index(&groceries, 1), "panettone");
    }
}