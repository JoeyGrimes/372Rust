use crossterm::event::{read, Event, KeyCode};
use crossterm::terminal::{enable_raw_mode, disable_raw_mode};

fn get_input(grid: &Vec<Vec<i32>>) {
    enable_raw_mode().unwrap();


    loop {
        if let Event::Key(key) = read().unwrap() {
            match key.code {
                KeyCode::Up => println!("Up\r"),
                KeyCode::Down => println!("Down\r"),
                KeyCode::Left => println!("Left\r"),
                KeyCode::Right => println!("Right\r"),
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

fn create_grid() -> Vec<Vec<i32>>{
    let mut grid: Vec<Vec<i32>> = vec![vec![0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            grid[i][j] = 0;
        }
    }
    return grid;
}

//need collision detection for compatible numbers
//collision is single adjacent cell max of two per col

//only mark gameover if all tiles are populated with non zeros
fn is_game_over(grid: &Vec<Vec<i32>>) -> bool{
    for i in 0..4{
        for j in 0..4{
            if grid[i][j] == 0 {
                return false;
            }
        }
    }
    return true;
}

fn place_new_tile(grid: &mut Vec<Vec<i32>>) {
    let (row, col) = random_index(grid);
    let mut tile_val: i32 = 2;
    let prob: f64 = rand::random::<f64>();

    if prob >= 0.9 {
        tile_val = 4;
    }

    grid[row][col] = tile_val;
}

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

fn start_game(){

    let mut grid:Vec<Vec<i32>> = create_grid();
    while !is_game_over(&grid){
        place_new_tile(&mut grid);
        render_grid(&grid);
        get_input(&grid);

    }
    println!("Game Over!");
}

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
            if input == "\n"{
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

