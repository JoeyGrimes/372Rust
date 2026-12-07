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

// this to re-structure the move logic so there's not as much repetition in the code
fn make_move (grid: &mut Vec<Vec<i32>>) {

}

/*
Name: get_input()
Purpose: This function is responsible for taking in moves from the user and applying the correct move logic
to shift the board and combine numbers if needed.
Pre-condition: A move is made with one of the arrow keys
Post-condition: 
Parameters: Takes in the grid
Returns: Nothing, but makes the correct changes to the grid upon the direction the move is applied on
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
Purpose: Checks if the player has lost. The game is lost when there are no empty
squares and no two matching blocks next to each other
Pre-condition: A move has been made and the game needs to check for losing
Post-condition: The grid is unchanged
Parameters: Takes in the grid of numbers
Returns: True if the game is lost, false otherwise
*/
fn is_game_over_loss(grid: &Vec<Vec<i32>>) -> bool {
    for i in 0..4{
        for j in 0..4{
            if grid[i][j] == 0 || ( j+1 < 4 && grid[i][j] == grid[i][j+1]) || (i + 1 < 4 && grid[i][j] == grid[i+1][j]){
                // First checks on each is for bounds-checking and then we look down and right positions

                return false;
            }
        }
    }
    return true;
}

/*
Name: is_game_over_win()
Purpose: This is the condition where the game has been won. It's called every iteration of the game loop,
all it does is scan through the whole grid to find a block with 2048. If it succeeds, then the game ends.
Pre-condition: Move has been made and the game needs to check for winning
Post-condition: Determination is made if the person won or not
Parameters: Takes in the grid of numbers
Returns: True or False if the user won the game or not.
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
Purpose: Finds a new tile to place on via random_index()
Pre-condition: A move has been completed and a random index needs to be filled
Post-condition: New tile is placed and the grid needs to be re-rendered
Parameters: Takes in the 2 vectors representing the grid
Returns: Nothing but assigns the value to the random index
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
Purpose: Clears what was previously written to the terminal (old boards and moves)
Pre-condition: The game is in a state where a new board is about to be printed, so there's no
need to keep previous output.
Post-condition: Screen is cleared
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
Purpose: Picks a random tile location (loops until an empty is found)
which will serve as the next spot a number will spwan in on.
Pre-condition: The new number doesn't have a place to be spawned in on.
Post-condition: Empty index is found and returned
Parameters: Takes in the grid
Returns: 2 numbers which are the indices for that spot to put the new number in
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
Purpose: This function takes in vector of numbers which represents the current grid, and prints out a visual
representation of the grid.
Pre-condition: render grid is called in the game loop after each move to render the updated grid
Post-condition: The current grid is outputted and formatted to the screen reflecting changes a move made
to the grid
Parameters: Takes in the grid of i32s in a nested vector form
Returns: Nothing but prints out the grid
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
Purpose: This function is responsible for the start of a game of 2048. The loop runs until either win or loss
condition is met.
Pre-condition: The user clicked enter in the setup logic to start at game of 2048
Post-condition: The game loop goes forever until the one of the conditions is met
Parameters: None
Returns: Nothing but prints relevant information to the screen out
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
            // Only place a new tile if the grid has changed.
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