use std::rc::Rc;

pub trait Logger {
    fn warning(&self, msg: &str);
    fn info(&self, msg: &str);
    fn error(&self, msg: &str);
}

pub struct Tracker<'a> {
    logger: &'a dyn Logger,
    value: usize,
    max: usize,
}

impl<'a> Tracker<'a> {
    pub fn new(logger: &'a dyn Logger, max: usize) -> Tracker<'a> {
        Tracker {
            logger,
            value: 0,
            max,
        }
    }

    pub fn set_value(&mut self, track_value: &Rc<String>) {
        self.value = Rc::strong_count(track_value) - 1; // Subtract 1 to exclude track_value itself
        let percentage = (self.value as f64 / self.max as f64) * 100.0;

        if percentage >= 100.0 {
            self.logger.error("you are over your quota!");
        } else if percentage >= 70.0 {
            self.logger.warning(&format!(
                "you have used up over {}% of your quota! Proceeds with precaution",
                percentage.round() as usize
            ));
        }
    }

    pub fn peek(&self, track_value: &Rc<String>) {
        let value = Rc::strong_count(track_value) - 1; // Subtract 1 to exclude track_value itself
        let percentage = (value as f64 / self.max as f64) * 100.0;
        self.logger.info(&format!(
            "you are using up to {}% of your quota",
            percentage.round() as usize
        ));
    }
}