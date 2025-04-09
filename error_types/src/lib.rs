use std::time::{SystemTime, UNIX_EPOCH};

// FormError structure
#[derive(Debug, Eq, PartialEq)]
pub struct FormError {
    pub form_values: (&'static str, String),
    pub date: String,
    pub err: &'static str,
}

impl FormError {
    pub fn new(field_name: &'static str, field_value: String, err: &'static str) -> Self {
        // Get current time in seconds since epoch
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        // Simple conversion to "YYYY-MM-DD HH:MM:SS" format
        let naive = std::time::UNIX_EPOCH + std::time::Duration::from_secs(timestamp);
        let datetime = naive; // We'll use a basic approximation
        
        // This is a simplified version - for precise formatting we'd need chrono
        // For this exercise, we'll use a basic timestamp string
        let datetime_str = format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            1970 + timestamp / (365 * 24 * 3600), // rough year
            (timestamp % (365 * 24 * 3600)) / (30 * 24 * 3600) + 1, // rough month
            (timestamp % (30 * 24 * 3600)) / (24 * 3600) + 1, // rough day
            (timestamp % (24 * 3600)) / 3600, // hours
            (timestamp % 3600) / 60, // minutes
            timestamp % 60 // seconds
        );

        FormError {
            form_values: (field_name, field_value),
            date: datetime_str,
            err,
        }
    }
}

// Form structure
#[derive(Debug, Eq, PartialEq)]
pub struct Form {
    pub name: String,
    pub password: String,
}

impl Form {
    pub fn new(name: String, password: String) -> Self {
        Form { name, password }
    }

    pub fn validate(&self) -> Result<(), FormError> {
        // Validate name
        if self.name.is_empty() {
            return Err(FormError::new("name", self.name.clone(), "Username is empty"));
        }

        // Validate password length
        if self.password.len() < 8 {
            return Err(FormError::new(
                "password",
                self.password.clone(),
                "Password should be at least 8 characters long",
            ));
        }

        // Validate password composition
        let has_letter = self.password.chars().any(|c| c.is_ascii_alphabetic());
        let has_number = self.password.chars().any(|c| c.is_ascii_digit());
        let has_symbol = self.password.chars().any(|c| {
            c.is_ascii_punctuation() || c.is_ascii_graphic() && !c.is_ascii_alphanumeric()
        });

        if !(has_letter && has_number && has_symbol) {
            return Err(FormError::new(
                "password",
                self.password.clone(),
                "Password should be a combination of ASCII numbers, letters and symbols",
            ));
        }

        Ok(())
    }
}