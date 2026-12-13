use crate::app::AppState::Attached;

pub enum AppState {
    Idle,
    Attached(u32),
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
        self.state = Attached(new_process_id);

        // we gotta handle it somewhere, either here
        // or in run() loop
    }

    pub fn run(self) {
        match self.state {
            AppState::Idle => println!("idling..."),
            AppState::Attached(pid) => println!("attaching to {}", pid),
        }

        // debugging loop here
    }
}
