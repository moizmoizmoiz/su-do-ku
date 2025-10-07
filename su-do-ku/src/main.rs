use std::io::{self, Write};
// TODO: Use traits
fn is_valid(board: &[[u8; 9]; 9], row: usize, col: usize, digit: u8) -> bool {
    // Check if the digit is valid to be placed in the given row and column and the 3x3 subgrid
    // the subgrid is calculated from the division on 3. we get the start of the row for subgrid and the start col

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

fn find_empty(board: &[[u8; 9]; 9]) -> Option<(usize, usize)> {
    for r in 0..9 {
        for c in 0..9 {
            if board[r][c] == 0 {
                return Some((r, c));
            }
        }
    }
    None
    
}

fn solve_sudoku(board: &mut [[u8; 9]; 9]) -> bool {
    fn backtrack(board: &mut [[u8; 9]; 9]) -> bool {
        if let Some((row, col)) = find_empty(board) {
            for digit in 1..=9 {
                if is_valid(board, row, col, digit) {
                    board[row][col] = digit;
                    if backtrack(board) {
                        return true;
                    }
                    board[row][col] = 0;
                }
            }
            return false;
        }
        true
    }

    backtrack(board)
}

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
            "┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃  {} ",
            format_cell(row[0]),
            format_cell(row[1]),
            format_cell(row[2]),
            format_cell(row[3]),
            format_cell(row[4]),
            format_cell(row[5]),
            format_cell(row[6]),
            format_cell(row[7]),
            format_cell(row[8]),
            rownum - 1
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
    println!("  0   1   2   3   4   5   6   7   8\n");
}

fn string_parse(input: &str) -> [[u8; 9]; 9] {
    let mut board = [[0u8; 9]; 9];
    let cleaned_input: String = input.chars().filter(|c| !c.is_whitespace()).collect();

    if cleaned_input.len() != 81 {
        panic!("Input must have exactly 81 digits (0-9) for Sudoku!");
    }

    for (i, ch) in cleaned_input.chars().enumerate() {
        let r = i / 9;
        let c = i % 9;
        board[r][c] = ch.to_digit(10).unwrap() as u8;
    }

    board
}

fn main() {
    let mut input = String::new();
    println!("Enter Sudoku board as 81 digits (use 0 for empty cells):");

    // 200009000090500060815070900100067090900450002030000008050000820400000016300200007
    // 006500000705002300030000080050096070104000008000820000020000090007200400000007500
    // 000070004009400000000005107068901000007003500000060011009200002054000000600800200
    // 000700350000006001100920000205400000060080020000002507000067008700500000016008000

    io::stdout().flush().unwrap(); // prompt shows before input
    io::stdin().read_line(&mut input).unwrap();

    let mut board = string_parse(&input);

    println!("Initial board:");
    display_board(&board);

    if solve_sudoku(&mut board) {
        println!("Solved!");
        display_board(&board);
    } else {
        println!("This board is unsolvable!");
    }
}
