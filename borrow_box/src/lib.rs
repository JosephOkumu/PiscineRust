#[derive(Debug, Clone, Eq, PartialEq)]
pub struct GameSession {
    pub id: u32,
    pub p1: (String, u16),
    pub p2: (String, u16),
    pub nb_games: u16
}

impl GameSession {
    pub fn new(id: u32, p1_name: String, p2_name: String, nb_games: u16) -> Box<GameSession> {
        Box::new(GameSession {
            id,
            p1: (p1_name, 0),
            p2: (p2_name, 0),
            nb_games
        })
    }

    pub fn read_winner(&self) -> (String, u16) {
        let p1_score = self.p1.1;
        let p2_score = self.p2.1;
        
        // Check if game is finished and one player has won
        let winning_score = (self.nb_games + 1) / 2;
        if p1_score >= winning_score {
            return (self.p1.0.clone(), p1_score);
        }
        if p2_score >= winning_score {
            return (self.p2.0.clone(), p2_score);
        }
        
        // If scores are equal
        if p1_score == p2_score {
            return (String::from("Same score! tied"), p1_score);
        }
        
        // If game is not finished and scores are different
        if p1_score > p2_score {
            (self.p1.0.clone(), p1_score)
        } else {
            (self.p2.0.clone(), p2_score)
        }
    }

    pub fn update_score(&mut self, user_name: String) {
        // Check if game is finished
        let total_games = self.p1.1 + self.p2.1;
        let winning_score = (self.nb_games + 1) / 2;
        
        if total_games >= self.nb_games || self.p1.1 >= winning_score || self.p2.1 >= winning_score {
            return;
        }

        // Update score for matching player
        if user_name == self.p1.0 {
            self.p1.1 += 1;
        } else if user_name == self.p2.0 {
            self.p2.1 += 1;
        }
    }

    pub fn delete(self) -> String {
        format!("game deleted: id -> {}", self.id)
    }
}