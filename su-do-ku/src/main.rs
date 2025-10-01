fn is_valid(board: &mut [[u8; 9]; 9], row: usize, col: usize, digit: u8) -> bool {
    for c in 0..9 {
        if board[row][c] == digit {
            return false;
        }
    }

    for r in 0..9 {
        if board[r][col] == digit {
            return false;
        }
    }

    let start_row: usize = (row / 3) * 3;
    let start_col: usize = (col / 3) * 3;

    for r in start_row..start_row + 3 {
        for c in start_col..start_col + 3 {
            if board[r][c] == digit {
                return false;
            }
        }
    }

    return true;
}

// fn solve_sudoku(board: &mut [[u8; 9]; 9]) -> [[u8; 9]; 9] {

// }

fn format_cell(value: u8) -> String {
    if value == 0 {
        String::from(" ")
    } else {
        format!("\x1b[34m{}\x1b[0m", value)
    }
}

fn display_board(&board: &[[u8; 9]; 9]) {
    println!("\n┏━━━┯━━━┯━━━┳━━━┯━━━┯━━━┳━━━┯━━━┯━━━┓");
    let mut rownum = 1;

    //TODO: Can use enumerate too for much cleaner code
    for row in board.iter() {
        println!(
            "┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃",
            format_cell(row[0]),
            format_cell(row[1]),
            format_cell(row[2]),
            format_cell(row[3]),
            format_cell(row[4]),
            format_cell(row[5]),
            format_cell(row[6]),
            format_cell(row[7]),
            format_cell(row[8])
        );

        // TODO: 3 and 6 in same if block
        if rownum == 3 {
            println!("┣━━━┿━━━┿━━━╋━━━┿━━━┿━━━╋━━━┿━━━┿━━━┫");
        } else if rownum == 6 {
            println!("┣━━━┿━━━┿━━━╋━━━┿━━━┿━━━╋━━━┿━━━┿━━━┫");
        } else if rownum != 9 {
            println!("┠┄┄┄┼┄┄┄┼┄┄┄╂┄┄┄┼┄┄┄┼┄┄┄╂┄┄┄┼┄┄┄┼┄┄┄┨");
        }
        rownum = rownum + 1;
    }

    println!("┗━━━┷━━━┷━━━┻━━━┷━━━┷━━━┻━━━┷━━━┷━━━┛\n");
}

fn main() {
    let mut board: [[u8; 9]; 9] = [
        [3, 0, 6, 5, 0, 8, 4, 0, 0],
        [5, 2, 0, 0, 0, 0, 0, 0, 0],
        [0, 8, 7, 0, 0, 0, 0, 3, 1],
        [0, 0, 3, 0, 1, 0, 0, 8, 0],
        [9, 0, 0, 8, 6, 3, 0, 0, 5],
        [0, 5, 0, 0, 9, 0, 6, 0, 0],
        [1, 3, 0, 0, 0, 0, 2, 5, 0],
        [0, 0, 0, 0, 0, 0, 0, 7, 4],
        [0, 0, 5, 2, 0, 6, 3, 0, 0],
    ];

    display_board(&board);

    println!("{}", is_valid(&mut board, 0, 1, 7));
}
