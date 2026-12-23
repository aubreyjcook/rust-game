use macroquad::prelude::*;

/// Menu options, in display order. Index 0 = Start, 1 = Exit.
const MENU_OPTIONS: [&str; 2] = ["Start", "Exit"];

const WINDOW_WIDTH: i32 = 800;
const WINDOW_HEIGHT: i32 = 600;

fn window_conf() -> Conf {
    Conf {
        window_title: "Rust Game".to_owned(),
        window_width: WINDOW_WIDTH,
        window_height: WINDOW_HEIGHT,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut selected: usize = 0;

    loop {
        // --- Input ---

        // Move selection up (wraps around).
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            selected = (selected + MENU_OPTIONS.len() - 1) % MENU_OPTIONS.len();
        }

        // Move selection down (wraps around).
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            selected = (selected + 1) % MENU_OPTIONS.len();
        }

        // Confirm the selected option.
        if is_key_pressed(KeyCode::Enter) {
            match selected {
                0 => {
                    // Start: does nothing for now.
                }
                1 => return, // Exit: close the program.
                _ => unreachable!(),
            }
        }

        // Escape also closes the program.
        if is_key_pressed(KeyCode::Escape) {
            return;
        }

        // --- Draw ---

        clear_background(Color::from_rgba(18, 18, 26, 255));

        draw_menu(selected);

        next_frame().await;
    }
}

fn draw_menu(selected: usize) {
    // Title.
    let title = "RUST GAME";
    let title_size = 72.0;
    let title_dims = measure_text(title, None, title_size as u16, 1.0);
    draw_text(
        title,
        (screen_width() - title_dims.width) / 2.0,
        screen_height() * 0.28,
        title_size,
        GOLD,
    );

    // Options.
    let option_size = 44.0;
    let line_spacing = 64.0;
    let mut y = screen_height() * 0.45;

    for (index, option) in MENU_OPTIONS.iter().enumerate() {
        let label = if index == selected {
            format!("> {option} <")
        } else {
            format!("  {option}  ")
        };
        let color = if index == selected { WHITE } else { GRAY };
        let dims = measure_text(&label, None, option_size as u16, 1.0);
        draw_text(&label, (screen_width() - dims.width) / 2.0, y, option_size, color);
        y += line_spacing;
    }

    // Hint line at the bottom.
    let hint = "Up/Down to choose  -  Enter to confirm  -  Esc to quit";
    let hint_size = 20.0;
    let hint_dims = measure_text(hint, None, hint_size as u16, 1.0);
    draw_text(
        hint,
        (screen_width() - hint_dims.width) / 2.0,
        screen_height() - 40.0,
        hint_size,
        Color::from_rgba(140, 140, 150, 255),
    );
}
