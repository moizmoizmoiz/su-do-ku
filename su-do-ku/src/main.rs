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
    let board: [[u8; 9]; 9] = [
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
}
