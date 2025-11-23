#[derive(Debug, Copy, Clone)]
struct GameState {
    hallway: [Option<char>; 7],
    rooms: [[Option<char>; 2]; 4], // room[x][0] is bottom, room[0][y] is left
    energy: u32,
}

#[derive(Debug, Copy, Clone)]
struct GameState2 {
    hallway: [Option<char>; 7],
    rooms: [[Option<char>; 4]; 4], // room[x][0] is bottom, room[0][y] is left
    energy: u32,
}

impl GameState {
    fn new(
        room1_0: char,
        room1_1: char,
        room2_0: char,
        room2_1: char,
        room3_0: char,
        room3_1: char,
        room4_0: char,
        room4_1: char,
    ) -> GameState {
        GameState {
            hallway: [None; 7],
            rooms: [
                [Some(room1_0), Some(room1_1)],
                [Some(room2_0), Some(room2_1)],
                [Some(room3_0), Some(room3_1)],
                [Some(room4_0), Some(room4_1)],
            ],
            energy: 0,
        }
    }

    fn won(&self) -> bool {
        (self.rooms[0][0] == Some('A'))
            && (self.rooms[0][1] == Some('A'))
            && (self.rooms[1][0] == Some('B'))
            && (self.rooms[1][1] == Some('B'))
            && (self.rooms[2][0] == Some('C'))
            && (self.rooms[2][1] == Some('C'))
            && (self.rooms[3][0] == Some('D'))
            && (self.rooms[3][1] == Some('D'))
    }

    fn cost(t: char, steps: usize) -> u32 {
        steps as u32
            * match t {
                'A' => 1,
                'B' => 10,
                'C' => 100,
                'D' => 1000,
                _ => unreachable!(),
            }
    }

    fn can_move_from_hallway(
        &self,
        hallway_idx: usize,
        room_num: usize,
        room_pos: usize,
    ) -> Option<u32> {
        if self.rooms[room_num][room_pos].is_some() {
            // Destination room is occupied
            return None;
        }
        if (room_pos == 0) && self.rooms[room_num][1].is_some() {
            // The entry of the room is occupied
            return None;
        }
        if (room_pos == 1) && self.rooms[room_num][0].is_none() {
            // If the bottom of the room is empty do not go to the entrance only
            return None;
        }

        let t = self.hallway[hallway_idx].unwrap();
        if (t == 'A')
            && ((room_num != 0)
                || (self.rooms[0][0].is_some() && (self.rooms[0][0] != Some(t)))
                || (self.rooms[0][1].is_some() && (self.rooms[0][1] != Some(t))))
        {
            // A can only go to room[0] and can only if room[0][x] does not contain != A
            return None;
        }
        if (t == 'B')
            && ((room_num != 1)
                || (self.rooms[1][0].is_some() && (self.rooms[1][0] != Some(t)))
                || (self.rooms[1][1].is_some() && (self.rooms[1][1] != Some(t))))
        {
            return None;
        }
        if (t == 'C')
            && ((room_num != 2)
                || (self.rooms[2][0].is_some() && (self.rooms[2][0] != Some(t)))
                || (self.rooms[2][1].is_some() && (self.rooms[2][1] != Some(t))))
        {
            return None;
        }
        if (t == 'D')
            && ((room_num != 3)
                || (self.rooms[3][0].is_some() && (self.rooms[3][0] != Some(t)))
                || (self.rooms[3][1].is_some() && (self.rooms[3][1] != Some(t))))
        {
            return None;
        }

        let dest = if hallway_idx <= (room_num + 1) {
            room_num + 1
        } else {
            room_num + 2
        };

        if hallway_idx == dest {
            Some(GameState::cost(t, 3 - room_pos))
        } else if hallway_idx < dest {
            for idx in (hallway_idx + 1)..=dest {
                if self.hallway[idx].is_some() {
                    return None;
                }
            }
            if hallway_idx > 0 {
                Some(GameState::cost(t, 2 * (dest - hallway_idx) + 3 - room_pos))
            } else {
                Some(GameState::cost(
                    t,
                    2 * (dest - hallway_idx) - 1 + 3 - room_pos,
                ))
            }
        } else {
            for idx in dest..hallway_idx {
                if self.hallway[idx].is_some() {
                    return None;
                }
            }
            if hallway_idx < 6 {
                Some(GameState::cost(t, 2 * (hallway_idx - dest) + 3 - room_pos))
            } else {
                Some(GameState::cost(
                    t,
                    2 * (hallway_idx - dest) - 1 + 3 - room_pos,
                ))
            }
        }
    }

    fn can_move_to_hallway(
        &self,
        hallway_idx: usize,
        room_num: usize,
        room_pos: usize,
    ) -> Option<u32> {
        if self.hallway[hallway_idx].is_some() {
            // Destination is occupied
            return None;
        }
        if (room_pos == 0) && (self.rooms[room_num][1].is_some()) {
            // The entry of the room is occupied
            return None;
        }

        let t = self.rooms[room_num][room_pos].unwrap();
        if (t == 'A')
            && (room_num == 0)
            && ((room_pos == 0) || ((room_pos == 1) && (self.rooms[0][0] == Some(t))))
        {
            // Unnecessary
            return None;
        }
        if (t == 'B')
            && (room_num == 1)
            && ((room_pos == 0) || ((room_pos == 1) && (self.rooms[1][0] == Some(t))))
        {
            // Unnecessary
            return None;
        }
        if (t == 'C')
            && (room_num == 2)
            && ((room_pos == 0) || ((room_pos == 1) && (self.rooms[2][0] == Some(t))))
        {
            // Unnecessary
            return None;
        }
        if (t == 'D')
            && (room_num == 3)
            && ((room_pos == 0) || ((room_pos == 1) && (self.rooms[3][0] == Some(t))))
        {
            // Unnecessary
            return None;
        }

        let exit = if hallway_idx <= (room_num + 1) {
            room_num + 1
        } else {
            room_num + 2
        };

        if hallway_idx <= exit {
            for idx in hallway_idx..=exit {
                if self.hallway[idx].is_some() {
                    return None;
                }
            }
            if hallway_idx > 0 {
                Some(GameState::cost(t, 2 * (exit - hallway_idx) + 3 - room_pos))
            } else {
                Some(GameState::cost(
                    t,
                    2 * (exit - hallway_idx) - 1 + 3 - room_pos,
                ))
            }
        } else {
            for idx in exit..=hallway_idx {
                if self.hallway[idx].is_some() {
                    return None;
                }
            }
            if hallway_idx < 6 {
                Some(GameState::cost(t, 2 * (hallway_idx - exit) + 3 - room_pos))
            } else {
                Some(GameState::cost(
                    t,
                    2 * (hallway_idx - exit) - 1 + 3 - room_pos,
                ))
            }
        }
    }

    fn generate_next_states(&self) -> Vec<GameState> {
        let mut res = Vec::new();
        for hallway_idx in 0..self.hallway.len() {
            if self.hallway[hallway_idx].is_none() {
                continue;
            }
            for room_num in 0..4 {
                for room_pos in 0..2 {
                    if let Some(cost) = self.can_move_from_hallway(hallway_idx, room_num, room_pos)
                    {
                        let mut new_state = *self;
                        new_state.energy += cost;
                        new_state.rooms[room_num][room_pos] = new_state.hallway[hallway_idx];
                        new_state.hallway[hallway_idx] = None;
                        res.push(new_state);
                    }
                }
            }
        }

        for room_num in 0..4 {
            for room_pos in 0..2 {
                if self.rooms[room_num][room_pos].is_none() {
                    continue;
                }

                for hallway_idx in 0..self.hallway.len() {
                    if let Some(cost) = self.can_move_to_hallway(hallway_idx, room_num, room_pos) {
                        let mut new_state = *self;
                        new_state.energy += cost;
                        new_state.hallway[hallway_idx] = new_state.rooms[room_num][room_pos];
                        new_state.rooms[room_num][room_pos] = None;
                        res.push(new_state);
                    }
                }
            }
        }
        res
    }

    fn solve(&self) -> u32 {
        let mut to_explore = vec![*self];
        let mut best_win: Option<GameState> = None;
        while let Some(state) = to_explore.pop() {
            if let Some(bw) = best_win {
                if state.energy >= bw.energy {
                    continue;
                }
            }

            let mut new_states = state.generate_next_states();
            for s in &new_states {
                if s.won() {
                    if let Some(bw) = best_win {
                        if s.energy < bw.energy {
                            best_win = Some(*s);
                        }
                    } else {
                        best_win = Some(*s);
                    }
                }
            }
            new_states.retain(|gs| !gs.won());
            if let Some(bw) = best_win {
                new_states.retain(|gs| gs.energy < bw.energy);
            }
            to_explore.extend(new_states);
        }

        best_win.unwrap().energy
    }
}

impl GameState2 {
    fn new(
        room1_0: char,
        room1_1: char,
        room2_0: char,
        room2_1: char,
        room3_0: char,
        room3_1: char,
        room4_0: char,
        room4_1: char,
    ) -> GameState2 {
        GameState2 {
            hallway: [None; 7],
            rooms: [
                [Some(room1_0), Some('D'), Some('D'), Some(room1_1)],
                [Some(room2_0), Some('B'), Some('C'), Some(room2_1)],
                [Some(room3_0), Some('A'), Some('B'), Some(room3_1)],
                [Some(room4_0), Some('C'), Some('A'), Some(room4_1)],
            ],
            energy: 0,
        }
    }

    fn won(&self) -> bool {
        (self.rooms[0][0] == Some('A'))
            && (self.rooms[0][1] == Some('A'))
            && (self.rooms[0][2] == Some('A'))
            && (self.rooms[0][3] == Some('A'))
            && (self.rooms[1][0] == Some('B'))
            && (self.rooms[1][1] == Some('B'))
            && (self.rooms[1][2] == Some('B'))
            && (self.rooms[1][3] == Some('B'))
            && (self.rooms[2][0] == Some('C'))
            && (self.rooms[2][1] == Some('C'))
            && (self.rooms[2][2] == Some('C'))
            && (self.rooms[2][3] == Some('C'))
            && (self.rooms[3][0] == Some('D'))
            && (self.rooms[3][1] == Some('D'))
            && (self.rooms[3][2] == Some('D'))
            && (self.rooms[3][3] == Some('D'))
    }

    fn cost(t: char, steps: usize) -> u32 {
        steps as u32
            * match t {
                'A' => 1,
                'B' => 10,
                'C' => 100,
                'D' => 1000,
                _ => unreachable!(),
            }
    }

    fn can_move_from_hallway(
        &self,
        hallway_idx: usize,
        room_num: usize,
        room_pos: usize,
    ) -> Option<u32> {
        if self.rooms[room_num][room_pos].is_some() {
            // Destination room is occupied
            return None;
        }
        if ((room_pos == 0)
            && (self.rooms[room_num][1].is_some()
                || self.rooms[room_num][2].is_some()
                || self.rooms[room_num][3].is_some()))
            || ((room_pos == 1)
                && (self.rooms[room_num][2].is_some() || self.rooms[room_num][3].is_some()))
            || ((room_pos == 2) && self.rooms[room_num][3].is_some())
        {
            // The entry of the room is occupied
            return None;
        }
        if ((room_pos == 1) && self.rooms[room_num][0].is_none())
            || ((room_pos == 2) && self.rooms[room_num][1].is_none())
            || ((room_pos == 3) && self.rooms[room_num][2].is_none())
        {
            // If the bottom of the room is empty do not go to the entrance only
            return None;
        }

        let t = self.hallway[hallway_idx].unwrap();
        if (t == 'A')
            && ((room_num != 0)
                || (self.rooms[0][0].is_some() && (self.rooms[0][0] != Some(t)))
                || (self.rooms[0][1].is_some() && (self.rooms[0][1] != Some(t)))
                || (self.rooms[0][2].is_some() && (self.rooms[0][2] != Some(t)))
                || (self.rooms[0][3].is_some() && (self.rooms[0][3] != Some(t))))
        {
            // A can only go to room[0] and can only if room[0][x] does not contain != A
            return None;
        }
        if (t == 'B')
            && ((room_num != 1)
                || (self.rooms[1][0].is_some() && (self.rooms[1][0] != Some(t)))
                || (self.rooms[1][1].is_some() && (self.rooms[1][1] != Some(t)))
                || (self.rooms[1][2].is_some() && (self.rooms[1][2] != Some(t)))
                || (self.rooms[1][3].is_some() && (self.rooms[1][3] != Some(t))))
        {
            return None;
        }
        if (t == 'C')
            && ((room_num != 2)
                || (self.rooms[2][0].is_some() && (self.rooms[2][0] != Some(t)))
                || (self.rooms[2][1].is_some() && (self.rooms[2][1] != Some(t)))
                || (self.rooms[2][2].is_some() && (self.rooms[2][2] != Some(t)))
                || (self.rooms[2][3].is_some() && (self.rooms[2][3] != Some(t))))
        {
            return None;
        }
        if (t == 'D')
            && ((room_num != 3)
                || (self.rooms[3][0].is_some() && (self.rooms[3][0] != Some(t)))
                || (self.rooms[3][1].is_some() && (self.rooms[3][1] != Some(t)))
                || (self.rooms[3][2].is_some() && (self.rooms[3][2] != Some(t)))
                || (self.rooms[3][3].is_some() && (self.rooms[3][3] != Some(t))))
        {
            return None;
        }

        let dest = if hallway_idx <= (room_num + 1) {
            room_num + 1
        } else {
            room_num + 2
        };

        if hallway_idx == dest {
            Some(GameState2::cost(t, 5 - room_pos))
        } else if hallway_idx < dest {
            for idx in (hallway_idx + 1)..=dest {
                if self.hallway[idx].is_some() {
                    return None;
                }
            }
            if hallway_idx > 0 {
                Some(GameState2::cost(t, 2 * (dest - hallway_idx) + 5 - room_pos))
            } else {
                Some(GameState2::cost(
                    t,
                    2 * (dest - hallway_idx) - 1 + 5 - room_pos,
                ))
            }
        } else {
            for idx in dest..hallway_idx {
                if self.hallway[idx].is_some() {
                    return None;
                }
            }
            if hallway_idx < 6 {
                Some(GameState2::cost(t, 2 * (hallway_idx - dest) + 5 - room_pos))
            } else {
                Some(GameState2::cost(
                    t,
                    2 * (hallway_idx - dest) - 1 + 5 - room_pos,
                ))
            }
        }
    }

    fn can_move_to_hallway(
        &self,
        hallway_idx: usize,
        room_num: usize,
        room_pos: usize,
    ) -> Option<u32> {
        if self.hallway[hallway_idx].is_some() {
            // Destination is occupied
            return None;
        }
        if ((room_pos == 0)
            && (self.rooms[room_num][1].is_some()
                || self.rooms[room_num][2].is_some()
                || self.rooms[room_num][3].is_some()))
            || ((room_pos == 1)
                && (self.rooms[room_num][2].is_some() || self.rooms[room_num][3].is_some()))
            || ((room_pos == 2) && self.rooms[room_num][3].is_some())
        {
            // The entry of the room is occupied
            return None;
        }

        let t = self.rooms[room_num][room_pos].unwrap();
        if (t == 'A')
            && (room_num == 0)
            && ((room_pos == 0)
                || ((room_pos == 1) && (self.rooms[0][0] == Some(t)))
                || ((room_pos == 2)
                    && (self.rooms[0][0] == Some(t))
                    && (self.rooms[0][1] == Some(t)))
                || ((room_pos == 3)
                    && (self.rooms[0][0] == Some(t))
                    && (self.rooms[0][1] == Some(t))
                    && (self.rooms[0][2] == Some(t))))
        {
            // Unnecessary
            return None;
        }
        if (t == 'B')
            && (room_num == 1)
            && ((room_pos == 0)
                || ((room_pos == 1) && (self.rooms[1][0] == Some(t)))
                || ((room_pos == 2)
                    && (self.rooms[1][0] == Some(t))
                    && (self.rooms[1][1] == Some(t)))
                || ((room_pos == 3)
                    && (self.rooms[1][0] == Some(t))
                    && (self.rooms[1][1] == Some(t))
                    && (self.rooms[1][2] == Some(t))))
        {
            // Unnecessary
            return None;
        }
        if (t == 'C')
            && (room_num == 2)
            && ((room_pos == 0)
                || ((room_pos == 1) && (self.rooms[2][0] == Some(t)))
                || ((room_pos == 2)
                    && (self.rooms[2][0] == Some(t))
                    && (self.rooms[2][1] == Some(t)))
                || ((room_pos == 3)
                    && (self.rooms[2][0] == Some(t))
                    && (self.rooms[2][1] == Some(t))
                    && (self.rooms[2][2] == Some(t))))
        {
            // Unnecessary
            return None;
        }
        if (t == 'D')
            && (room_num == 3)
            && ((room_pos == 0)
                || ((room_pos == 1) && (self.rooms[3][0] == Some(t)))
                || ((room_pos == 2)
                    && (self.rooms[3][0] == Some(t))
                    && (self.rooms[3][1] == Some(t)))
                || ((room_pos == 3)
                    && (self.rooms[3][0] == Some(t))
                    && (self.rooms[3][1] == Some(t))
                    && (self.rooms[3][2] == Some(t))))
        {
            // Unnecessary
            return None;
        }

        let exit = if hallway_idx <= (room_num + 1) {
            room_num + 1
        } else {
            room_num + 2
        };

        if hallway_idx <= exit {
            for idx in hallway_idx..=exit {
                if self.hallway[idx].is_some() {
                    return None;
                }
            }
            if hallway_idx > 0 {
                Some(GameState2::cost(t, 2 * (exit - hallway_idx) + 5 - room_pos))
            } else {
                Some(GameState2::cost(
                    t,
                    2 * (exit - hallway_idx) - 1 + 5 - room_pos,
                ))
            }
        } else {
            for idx in exit..=hallway_idx {
                if self.hallway[idx].is_some() {
                    return None;
                }
            }
            if hallway_idx < 6 {
                Some(GameState2::cost(t, 2 * (hallway_idx - exit) + 5 - room_pos))
            } else {
                Some(GameState2::cost(
                    t,
                    2 * (hallway_idx - exit) - 1 + 5 - room_pos,
                ))
            }
        }
    }

    fn generate_next_states(&self) -> Vec<GameState2> {
        let mut res = Vec::new();
        for hallway_idx in 0..self.hallway.len() {
            if self.hallway[hallway_idx].is_none() {
                continue;
            }
            for room_num in 0..4 {
                for room_pos in 0..4 {
                    if let Some(cost) = self.can_move_from_hallway(hallway_idx, room_num, room_pos)
                    {
                        let mut new_state = *self;
                        new_state.energy += cost;
                        new_state.rooms[room_num][room_pos] = new_state.hallway[hallway_idx];
                        new_state.hallway[hallway_idx] = None;
                        res.push(new_state);
                    }
                }
            }
        }

        for room_num in 0..4 {
            for room_pos in 0..4 {
                if self.rooms[room_num][room_pos].is_none() {
                    continue;
                }

                for hallway_idx in 0..self.hallway.len() {
                    if let Some(cost) = self.can_move_to_hallway(hallway_idx, room_num, room_pos) {
                        let mut new_state = *self;
                        new_state.energy += cost;
                        new_state.hallway[hallway_idx] = new_state.rooms[room_num][room_pos];
                        new_state.rooms[room_num][room_pos] = None;
                        res.push(new_state);
                    }
                }
            }
        }
        res
    }

    fn solve(&self) -> u32 {
        let mut to_explore = vec![*self];
        let mut best_win: Option<GameState2> = None;
        while let Some(state) = to_explore.pop() {
            if let Some(bw) = best_win {
                if state.energy >= bw.energy {
                    continue;
                }
            }

            let mut new_states = state.generate_next_states();
            for s in &new_states {
                if s.won() {
                    if let Some(bw) = best_win {
                        if s.energy < bw.energy {
                            best_win = Some(*s);
                        }
                    } else {
                        best_win = Some(*s);
                    }
                }
            }
            new_states.retain(|gs| !gs.won());
            if let Some(bw) = best_win {
                new_states.retain(|gs| gs.energy < bw.energy);
            }
            to_explore.extend(new_states);
        }

        best_win.unwrap().energy
    }
}

fn main() {
    let game = GameState::new('D', 'B', 'D', 'C', 'A', 'C', 'A', 'B');
    println!("Part 1 = {}", game.solve());
    let game = GameState2::new('D', 'B', 'D', 'C', 'A', 'C', 'A', 'B');
    println!("Part 2 = {}", game.solve());
}
