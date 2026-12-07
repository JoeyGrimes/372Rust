/*
 | Name:   Joe Grimes, Michael Massenheimer
 | Course: CSC 372
 | Assignment: Project Part 3
 | Instructor: L. McCann
 | Due Date: 12/07/2026 2:00 PM
 |
 | Description: This project is the game 2048, a moving sliding puzzle where the user
 | presses the arrow keys on the keyboard to move number cubes around. When 2 number cubes
 | have the same value, they are combined. You start out with small numbers, like 2s and 4s,
 | and a new block appears every move. The goal is to try and get to a point where you have one
 | block worth 2048. Our program includes a timer to see your time and a small local leaderboard
 | so you can see your best scores
 |
 | Language: rustc 1.1
 | Deficiencies: Know of no unsatisfied requirements and no logic errors
 */

use crossterm::event::{read, Event, KeyCode};
use crossterm::terminal::{enable_raw_mode, disable_raw_mode};
use std::time::Instant;
use crossterm::execute;
use crossterm::terminal::{Clear, ClearType};
use crossterm::cursor::MoveTo;
use std::io::stdout;
use std::fs;

const SCORE_FILE: &str = "scores.txt";

/*
Name: get_score()
Purpose: Adds up every tile on the board to get the player's score
Pre-condition: grid is a 4x4 board
Post-condition: grid is unchanged but score is calculated
Parameters: grid is the game board
Returns: the total of all tiles
*/

fn get_score(grid: &Vec<Vec<i32>>) -> i32 {
    let mut total = 0;
    for i in 0..4 {
        for j in 0..4 {
            total += grid[i][j];
        }
    }
    return total;
}

/*
Name: load_scores()
Purpose: Reads the saved scores from SCORE_FILE
Pre-condition: None
Post-condition: SCORE_FILE is unchanged and the saved scores are read
Parameters: None
Returns: the saved scores, or an empty list if there is no file yet
*/
fn load_scores() -> Vec<i32> {
    let text = fs::read_to_string(SCORE_FILE).unwrap_or_default();
    let mut scores: Vec<i32> = Vec::new();
    for line in text.lines() {
        if let Ok(n) = line.trim().parse::<i32>() {
            scores.push(n);
        }
    }
    return scores;
}

/*
Name: save_score()
Purpose: Adds a score to SCORE_FILE, keeping only the top 5
Pre-condition: None
Post-condition: SCORE_FILE holds the 5 highest scores, highest first
Parameters: score - the score to add
Returns: None
*/
fn save_score(score: i32) {
    let mut scores = load_scores();
    scores.push(score);
    scores.sort();
    scores.reverse();
    scores.truncate(5);

    let mut text = String::new();
    for s in &scores {
        text += &format!("{}\n", s);
    }
    if fs::write(SCORE_FILE, text).is_err() {
        println!("Could not save your score");
    }
}

/*
Name: show_scoreboard()
Purpose: Prints the top 5 saved scores
Pre-condition: None
Post-condition: None
Parameters: None
Returns: None
*/
fn show_scoreboard() {
    println!("Top scores:");
    let scores = load_scores();
    for (place, s) in scores.iter().enumerate() {
        println!("{}. {}", place + 1, s);
    }
}

/*
Name: get_input()
Purpose: 
Pre-condition: 
Post-condition: 
Parameters: None
Returns: None
*/
fn get_input(grid: &mut Vec<Vec<i32>>) {
    enable_raw_mode().unwrap();

    loop {
        if let Event::Key(key) = read().unwrap() {
            if key.kind != crossterm::event::KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Up => {
                    println!("Up\r");
                    for i in 0..4 {
                            // gets us each row in the grid, need to slide right
                            let mut combined = false;
                            for j in (0..4) {
                                let mut pos = 0;
                                // 2 conditions here: if current is a 0
                                if (grid[j][i] == 0) {

                                    while (j + pos < 4) {

                                        if (grid[j + pos][i] != 0) {
                                            //2 branches here, combine or don't combine
                                            
                                            // combine condition
                                            if (!combined && (j > 0) && grid[j+pos][i] == grid[j-1][i]) {
                                                combined = true;
                                                grid[j+pos][i] = 0;
                                                grid[j-1][i] *= 2;
                                            }
                                            
                                            // don't combine condition
                                            else {
                                                combined = false;
                                                grid[j][i] = grid[j+pos][i];
                                                grid[j+pos][i] = 0;
                                                break;
                                            }
                                        }
                                        pos +=  1;
                                    }
                                }
                                // current is a nonzero items, this is for blocks right next to eachother
                                else {
                                    if (j + 1 < 4 && grid[j][i] == grid[j+1][i]) {
                                        grid[j][i] *= 2;
                                        grid[j+1][i] = 0;
                                        combined = true;
                                    }
                                }
                            }
                        }
                    break;
                }

                KeyCode::Down => {
                    println!("Down\r");
                    for i in 0..4 {
                            // gets us each row in the grid, need to slide right
                            let mut combined = false;
                            for j in (0..4).rev() {
                                let mut pos = 0;
                                // 2 conditions here: if current is a 0
                                if (grid[j][i] == 0) {

                                    while (j >= pos) {

                                        if (grid[j-pos][i] != 0) {
                                            //2 branches here, combine or don't combine
                                            
                                            // combine condition
                                            if (!combined && (j + 1 < 4) && grid[j-pos][i] == grid[j+1][i]) {
                                                combined = true;
                                                grid[j-pos][i] = 0;
                                                grid[j+1][i] *= 2;
                                            }
                                            
                                            // don't combine condition
                                            else {
                                                combined = false;
                                                grid[j][i] = grid[j-pos][i];
                                                grid[j-pos][i] = 0;
                                                break;
                                            }
                                        }
                                        pos +=  1;
                                    }
                                }
                                // current is a nonzero items, this is for blocks right next to eachother
                                else {
                                    if (j > 0 && grid[j][i] == grid[j-1][i]) {
                                        grid[j][i] *= 2;
                                        grid[j-1][i] = 0;
                                        combined = true;
                                    }
                                }
                            }
                        }
                    break;
                }

                KeyCode::Left => { 
                    println!("Left\r");
                    for i in 0..4 {
                            // gets us each row in the grid, need to slide right
                            let mut combined = false;
                            for j in (0..4) {
                                let mut pos = 0;
                                // 2 conditions here: if current is a 0
                                if (grid[i][j] == 0) {

                                    while (j + pos < 4) {

                                        if (grid[i][j + pos] != 0) {
                                            //2 branches here, combine or don't combine
                                            
                                            // combine condition
                                            if (!combined && (j > 0) && grid[i][j + pos] == grid[i][j - 1]) {
                                                combined = true;
                                                grid[i][j + pos] = 0;
                                                grid[i][j - 1] *= 2;
                                            }
                                            
                                            // don't combine condition
                                            else {
                                                combined = false;
                                                grid[i][j] = grid[i][j + pos];
                                                grid[i][j + pos] = 0;
                                                break;
                                            }
                                        }
                                        pos +=  1;
                                    }
                                }
                                // current is a nonzero items, this is for blocks right next to eachother
                                else {
                                    if (j + 1 < 4 && grid[i][j] == grid[i][j + 1]) {
                                        grid[i][j] *= 2;
                                        grid[i][j + 1] = 0;
                                        combined = true;
                                    }
                                }
                            }
                        }
                    
                    break;
                }

                KeyCode::Right => { 
                    println!("Right\r");

                        for i in 0..4 {
                            // gets us each row in the grid, need to slide right
                            let mut combined = false;
                            for j in (0..4).rev() {
                                let mut pos = 0;
                                // 2 conditions here: if current is a 0
                                if (grid[i][j] == 0) {

                                    while (j >= pos) {

                                        if (grid[i][j - pos] != 0) {
                                            //2 branches here, combine or don't combine
                                            
                                            // combine condition
                                            if (!combined && (j + 1 < 4) && grid[i][j - pos] == grid[i][j + 1]) {
                                                combined = true;
                                                grid[i][j - pos] = 0;
                                                grid[i][j+1] *= 2;
                                            }
                                            
                                            // don't combine condition
                                            else {
                                                combined = false;
                                                grid[i][j] = grid[i][j - pos];
                                                grid[i][j - pos] = 0;
                                                break;
                                            }
                                        }
                                        pos +=  1;
                                    }
                                }
                                // current is a nonzero items, this is for blocks right next to eachother
                                else {
                                    if (j > 0 && grid[i][j] == grid[i][j - 1]) {
                                        grid[i][j] *= 2;
                                        grid[i][j-1] = 0;
                                        combined = true;
                                    }
                                }
                            }
                        }

                    break;
                }

                KeyCode::Char('q') | KeyCode::Char('Q') => {
                    disable_raw_mode().unwrap();
                    std::process::exit(0);
                }

                _ => {}
            }
        }
    }

    disable_raw_mode().unwrap();
}

/*
Name: create_grid()
Purpose: Creates a grid of empty places where the blocks will sit. It's in the form
of a 2D vector of i32s.
Pre-condition: There is no board for the game to be played on.
Post-condition: Board is created and filled with 0s to represent empty squares.
Parameters: None
Returns: The grid itself
*/
fn create_grid() -> Vec<Vec<i32>>{
    let mut grid: Vec<Vec<i32>> = vec![vec![0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            grid[i][j] = 0;
        }
    }
    return grid;
}

/*
Name: is_game_over_loss()
Purpose: 
Pre-condition: 
Post-condition: 
Parameters: None
Returns: None
*/
fn is_game_over_loss(grid: &Vec<Vec<i32>>) -> bool {
    for i in 0..4{
        for j in 0..4{
            if grid[i][j] == 0 || ( j+1 < 4 && grid[i][j] == grid[i][j+1]) || (i + 1 < 4 && grid[i][j] == grid[i+1][j]){

                return false;
            }
        }
    }
    return true;
}

/*
Name: is_game_over_win()
Purpose: 
Pre-condition: 
Post-condition: 
Parameters: None
Returns: None
*/
fn is_game_over_win(grid: &Vec<Vec<i32>>) -> bool {
    for i in 0..4{
        for j in 0..4{
            if grid[i][j] == 2048 {
                return true;
            }
        }
    }
    return false;

}

/*
Name: place_new_tile()
Purpose: 
Pre-condition: 
Post-condition: 
Parameters: None
Returns: None
*/
fn place_new_tile(grid: &mut Vec<Vec<i32>>) {
    let (row, col) = random_index(grid);
    let mut tile_val: i32 = 2;
    let prob: f64 = rand::random::<f64>();

    if prob >= 0.9 {
        tile_val = 4;
    }

    grid[row][col] = tile_val;
}

/*
Name: clear_screen()
Purpose:
Pre-condition:
Post-condition:
Parameters: None
Returns: None
*/
fn clear_screen() {
    execute!(
        stdout(),
        Clear(ClearType::All),
        MoveTo(0, 0)
    ).unwrap();
}

/*
Name: random_index()
Purpose: 
Pre-condition: 
Post-condition: 
Parameters: None
Returns: None
*/
fn random_index(grid: &Vec<Vec<i32>>) -> (usize, usize) {
    let mut row: usize;
    let mut col: usize;

    loop {
        row = rand::random_range(0..4);
        col = rand::random_range(0..4);

        if grid[row][col] == 0 {
            break;
        }
    }

    return (row, col);
}

/*
Name: render_grid()
Purpose: 
Pre-condition: 
Post-condition: 
Parameters: None
Returns: None
*/
fn render_grid(grid: &Vec<Vec<i32>>) {
    println!("+---------+---------+---------+---------+");

    for i in 0..4 {
        println!("|         |         |         |         |");

        print!("|");

        for j in 0..4 {
            if grid[i][j] == 0 {
                print!("{:^9}|", "");
            }
            else {
                print!("{:^9}|", grid[i][j]);
            }
        }

        println!();
        println!("|         |         |         |         |");
        println!("+---------+---------+---------+---------+");
    }
}

/*
Name: start_game()
Purpose: 
Pre-condition: 
Post-condition: 
Parameters: None
Returns: None
*/
fn start_game(){
    let time = Instant::now();

    let mut grid:Vec<Vec<i32>> = create_grid();
    place_new_tile(&mut grid);

    while !is_game_over_loss(&grid) &&  !is_game_over_win(&grid) {
        clear_screen();
        let prev = grid.clone();
        render_grid(&grid);
        get_input(&mut grid);

        if (prev != grid) {
            place_new_tile(&mut grid);
        }

    }
    render_grid(&grid);

    if (is_game_over_win(&grid)) {
        println!("Game over, you win!");
    }
    else {
        println!("Game over, you lose!");
    }
    println!("Your time is: {} seconds", time.elapsed().as_secs());

    let score = get_score(&grid);
    println!("Your score: {}", score);
    save_score(score);
    show_scoreboard();
    }

/*
Name: main()
Purpose: Shows the title screen and then waits for the player to start the game via
enter. After each game it waits so the player can play another round
Pre-condition: None
Post-condition: The player typed q and pressed enter and the program has ended
Parameters: None
Returns: None
*/
fn main(){
        for _ in 0..40 {
            print!("#");
        }
        println!();

        println!("#{:^38}#", "");
        println!("#{:^38}#", "2048");
        println!("#{:^38}#", "");
        println!("#{:^38}#", "Press Enter to play");
        println!("#{:^38}#", "");
        println!("#{:^38}#", "Q to exit");
        println!("#{:^38}#", "");

        for _ in 0..40 {
            print!("#");
        }
        println!();

        loop {
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).unwrap();
            if input.trim().is_empty() {
                start_game();
            }
            else if input.trim() == "q" || input.trim() == "Q"{
                println!("Thank you for playing\n");
                std::process::exit(0);
            }
            else{
                println!("Please enter valid option. Enter or q");
            }
        }
    }