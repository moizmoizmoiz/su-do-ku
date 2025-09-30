fn format_cell (value: u8) -> String {

    if value == 0 {
String::from(" ")
} else {
    format!("\x1b[34m{}\x1b[0m", value)
}


}



fn display_board(&board: &[[u8; 9]; 9]) {
    /*
    Takes the board inpur arrar and uses unicode to display it as a sudoku board in terminal. borrowed array here using simple println!
    */



    println!("\n┏━━━┯━━━┯━━━┳━━━┯━━━┯━━━┳━━━┯━━━┯━━━┓");
    println!(
        "┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃",
        format_cell(board[0][0]),
        format_cell(board[0][1]),
        format_cell(board[0][2]),
        format_cell(board[0][3]),
        format_cell(board[0][4]),
        format_cell(board[0][5]),
        format_cell(board[0][6]),
        format_cell(board[0][7]),
        format_cell(board[0][8])
    );
    println!("┠┄┄┄┼┄┄┄┼┄┄┄╂┄┄┄┼┄┄┄┼┄┄┄╂┄┄┄┼┄┄┄┼┄┄┄┨");
    println!(
        "┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃",
        format_cell(board[1][0]),
        format_cell(board[1][1]),
        format_cell(board[1][2]),
        format_cell(board[1][3]),
        format_cell(board[1][4]),
        format_cell(board[1][5]),
        format_cell(board[1][6]),
        format_cell(board[1][7]),
        format_cell(board[1][8])
    );
    println!("┠┄┄┄┼┄┄┄┼┄┄┄╂┄┄┄┼┄┄┄┼┄┄┄╂┄┄┄┼┄┄┄┼┄┄┄┨");
    println!(
        "┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃",
        format_cell(board[2][0]),
        format_cell(board[2][1]),
        format_cell(board[2][2]),
        format_cell(board[2][3]),
        format_cell(board[2][4]),
        format_cell(board[2][5]),
        format_cell(board[2][6]),
        format_cell(board[2][7]),
        format_cell(board[2][8])
    );
    println!("┣━━━┿━━━┿━━━╋━━━┿━━━┿━━━╋━━━┿━━━┿━━━┫");
    println!(
        "┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃",
        format_cell(board[3][0]),
        format_cell(board[3][1]),
        format_cell(board[3][2]),
        format_cell(board[3][3]),
        format_cell(board[3][4]),
        format_cell(board[3][5]),
        format_cell(board[3][6]),
        format_cell(board[3][7]),
        format_cell(board[3][8])
    );
    println!("┠┄┄┄┼┄┄┄┼┄┄┄╂┄┄┄┼┄┄┄┼┄┄┄╂┄┄┄┼┄┄┄┼┄┄┄┨");
    println!(
        "┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃",
        format_cell(board[4][0]),
        format_cell(board[4][1]),
        format_cell(board[4][2]),
        format_cell(board[4][3]),
        format_cell(board[4][4]),
        format_cell(board[4][5]),
        format_cell(board[4][6]),
        format_cell(board[4][7]),
        format_cell(board[4][8])
    );
    println!("┠┄┄┄┼┄┄┄┼┄┄┄╂┄┄┄┼┄┄┄┼┄┄┄╂┄┄┄┼┄┄┄┼┄┄┄┨");
    println!(
        "┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃",
        format_cell(board[5][0]),
        format_cell(board[5][1]),
        format_cell(board[5][2]),
        format_cell(board[5][3]),
        format_cell(board[5][4]),
        format_cell(board[5][5]),
        format_cell(board[5][6]),
        format_cell(board[5][7]),
        format_cell(board[5][8])
    );
    println!("┣━━━┿━━━┿━━━╋━━━┿━━━┿━━━╋━━━┿━━━┿━━━┫");
    println!(
        "┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃",
        format_cell(board[6][0]),
        format_cell(board[6][1]),
        format_cell(board[6][2]),
        format_cell(board[6][3]),
        format_cell(board[6][4]),
        format_cell(board[6][5]),
        format_cell(board[6][6]),
        format_cell(board[6][7]),
        format_cell(board[6][8])
    );
    println!("┠┄┄┄┼┄┄┄┼┄┄┄╂┄┄┄┼┄┄┄┼┄┄┄╂┄┄┄┼┄┄┄┼┄┄┄┨");
    println!(
        "┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃",
        format_cell(board[7][0]),
        format_cell(board[7][1]),
        format_cell(board[7][2]),
        format_cell(board[7][3]),
        format_cell(board[7][4]),
        format_cell(board[7][5]),
        format_cell(board[7][6]),
        format_cell(board[7][7]),
        format_cell(board[7][8])
    );
    println!("┠┄┄┄┼┄┄┄┼┄┄┄╂┄┄┄┼┄┄┄┼┄┄┄╂┄┄┄┼┄┄┄┼┄┄┄┨");
    println!(
        "┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃ {} ┆ {} ┆ {} ┃",
        format_cell(board[8][0]),
        format_cell(board[8][1]),
        format_cell(board[8][2]),
        format_cell(board[8][3]),
        format_cell(board[8][4]),
        format_cell(board[8][5]),
        format_cell(board[8][6]),
        format_cell(board[8][7]),
        format_cell(board[8][8])
    );
    println!("┗━━━┷━━━┷━━━┻━━━┷━━━┷━━━┻━━━┷━━━┷━━━┛\n");
}

fn main() {
    let board: [[u8; 9]; 9] = [
        [3, 0, 6, 5, 0, 8, 4, 0, 0],
        [5, 2, 0, 0, 0, 0, 0, 0, 0],
        [0, 8, 7, 0, 0, 0, 0, 3, 1],
        [0, 0, 3, 0, 1, 0, 0, 8, 0],
        [9, 0, 0, 8, 6, 3, 0, 0, 5],
        [0, 5, 0, 0, 9, 0, 6, 0, 0],
        [1, 3, 0, 0, 0, 0, 2, 5, 0],
        [0, 0, 0, 0, 0, 0, 0, 7, 4],
        [0, 0, 5, 2, 0, 6, 3, 0, 0]
    ];

    display_board(&board);
}
