use macroquad::prelude::*;
use std::fmt::{self, Display};

pub enum AppState {
    Idle,
    Attached(u32),
}

impl Display for AppState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Idle => write!(f, "Idle"),
            Self::Attached(pid) => write!(f, "Attached({pid})"),
        }
    }
}

pub struct App {
    pub state: AppState,
}

impl App {
    pub fn new() -> Self {
        App {
            state: AppState::Idle,
        }
    }

    pub fn set_target(&mut self, new_process_id: u32) {
        self.state = AppState::Attached(new_process_id);

        // we gotta handle it somewhere, either here
        // or in run() loop
    }

    pub async fn run(self) {
        match self.state {
            AppState::Idle => println!("idling..."),
            AppState::Attached(pid) => println!("attaching to {}", pid),
        }

        // debugging loop here

        loop {
            clear_background(BLACK);

            draw_text(
                format!("State: {}", self.state),
                20.0,
                20.0,
                30.0,
                LIGHTGRAY,
            );

            next_frame().await
        }
    }
}
