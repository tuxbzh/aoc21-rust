use std::collections::HashMap;

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
struct GameState {
    player1_score: u32,
    player2_score: u32,
    player1_pos: u32,
    player2_pos: u32,
}

impl GameState {
    fn new(player1_pos: u32, player2_pos: u32) -> GameState {
        GameState {
            player1_score: 0,
            player2_score: 0,
            player1_pos,
            player2_pos,
        }
    }

    fn step_player1(&self, dice_p1: u32, win_score: u32) -> (GameState, bool) {
        let mut new_state = self.clone();

        new_state.player1_pos += dice_p1;
        if new_state.player1_pos > 10 {
            new_state.player1_pos -= ((new_state.player1_pos - 1) / 10) * 10;
        }
        new_state.player1_score += new_state.player1_pos;

        (new_state, new_state.player1_score >= win_score)
    }

    fn step_player2(&self, dice_p2: u32, win_score: u32) -> (GameState, bool) {
        let mut new_state = self.clone();

        new_state.player2_pos += dice_p2;
        if new_state.player2_pos > 10 {
            new_state.player2_pos -= ((new_state.player2_pos - 1) / 10) * 10;
        }
        new_state.player2_score += new_state.player2_pos;

        (new_state, new_state.player2_score >= win_score)
    }
}

struct Game1 {
    state: GameState,
    dice_val: u32,
    dice_roll: u32,
}

impl Game1 {
    fn new(player1_pos: u32, player2_pos: u32) -> Game1 {
        Game1 {
            state: GameState::new(player1_pos, player2_pos),
            dice_val: 1,
            dice_roll: 0,
        }
    }

    fn dice_roll(&mut self) -> u32 {
        let res = self.dice_val;
        self.dice_val += 1;
        if self.dice_val > 100 {
            self.dice_val = 1;
        }
        self.dice_roll += 1;
        res
    }

    fn dice_roll_thrice(&mut self) -> u32 {
        self.dice_roll() + self.dice_roll() + self.dice_roll()
    }

    fn step(&mut self) -> Option<u32> {
        let dice = self.dice_roll_thrice();
        let res_p1 = self.state.step_player1(dice, 1000);
        self.state = res_p1.0;
        if res_p1.1 {
            return Some(self.state.player2_score * self.dice_roll);
        }

        let dice = self.dice_roll_thrice();
        let res_p2 = self.state.step_player2(dice, 1000);
        self.state = res_p2.0;
        if res_p2.1 {
            return Some(self.state.player1_score * self.dice_roll);
        }

        None
    }
}

struct Game2 {
    state: HashMap<GameState, u64>,
    player1_win: u64,
    player2_win: u64,
    dice: HashMap<u32, u64>,
}

impl Game2 {
    fn new(player1_pos: u32, player2_pos: u32) -> Game2 {
        let mut state = HashMap::new();
        state.insert(GameState::new(player1_pos, player2_pos), 1);
        let mut dice = HashMap::new();
        dice.insert(3, 1);
        dice.insert(4, 3);
        dice.insert(5, 6);
        dice.insert(6, 7);
        dice.insert(7, 6);
        dice.insert(8, 3);
        dice.insert(9, 1);
        Game2 {
            state,
            player1_win: 0,
            player2_win: 0,
            dice,
        }
    }

    fn step(&mut self) {
        let mut state_after_p1 = HashMap::new();
        let mut state_after_p2 = HashMap::new();
        for (state, state_num) in self.state.iter() {
            for (dice, dice_num) in self.dice.iter() {
                let (new_state, win) = state.step_player1(*dice, 21);
                if win {
                    self.player1_win += *state_num * *dice_num;
                } else {
                    let e = state_after_p1.entry(new_state).or_insert(0);
                    *e += *state_num * *dice_num;
                }
            }
        }

        for (state, state_num) in state_after_p1.iter() {
            for (dice, dice_num) in self.dice.iter() {
                let (new_state, win) = state.step_player2(*dice, 21);
                if win {
                    self.player2_win += *state_num * *dice_num;
                } else {
                    let e = state_after_p2.entry(new_state).or_insert(0);
                    *e += *state_num * *dice_num;
                }
            }
        }

        self.state = state_after_p2;
    }
}

fn part1(player1_pos: u32, player2_pos: u32) -> u32 {
    let mut game = Game1::new(player1_pos, player2_pos);
    loop {
        if let Some(res) = game.step() {
            return res;
        }
    }
}

fn part2(player1_pos: u32, player2_pos: u32) -> u64 {
    let mut game = Game2::new(player1_pos, player2_pos);
    loop {
        game.step();
        if game.state.is_empty() {
            return game.player1_win.max(game.player2_win);
        }
    }
}

#[test]
fn test() {
    assert_eq!(part1(4, 8), 739785);
    assert_eq!(part2(4, 8), 444356092776315);
}

fn main() {
    println!("Part 1 = {}", part1(8, 7));
    println!("Part 2 = {}", part2(8, 7));
}
