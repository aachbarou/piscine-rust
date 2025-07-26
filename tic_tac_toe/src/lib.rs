pub fn tic_tac_toe(table: [[char; 3]; 3]) -> String {
    let players = ['X', 'O' ];
    for p in players {
        if horizontal(p, table) {
            return format!("player {} won  on horizontal", p);
        }else if vertical(p, table) {
            return format!("player {} won on  vertical ", p);
        } else if diagonals(p, table) {
            return format!("player {} won", p);
        }
    }
    return  "tie".to_string();
}
pub fn horizontal(player: char, table: [[char; 3]; 3]) -> bool {
    for row in 0..3 {
        if table[row][0] == player && table[row][1] == player && table[row][2] == player {
            return true;
        }
    }
    false
}

pub fn vertical(player: char, table: [[char; 3]; 3]) -> bool {
    for col in 0..3 {
        if table[0][col] == player && table[1][col] == player && table[2][col] == player {
            return true;
        }
    }
    false
}

pub fn diagonals(player: char, table: [[char; 3]; 3]) -> bool {

    if table[0][0] == player && table[1][1] == player && table[2][2] == player {
        return true;
    }
    if table[0][2] == player && table[1][1] == player && table[2][0] == player {
        return true;
    }
    false
}
