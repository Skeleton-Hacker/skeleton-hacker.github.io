use crate::shell::Shell;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmuxState {
    pub session_name: String,
    pub windows: Vec<Window>,
    pub active_window: usize,
    pub show_overview: bool,
    pub overview_selection: usize,
    #[serde(skip)]
    pub shell: Option<Shell>,  // Skip serialization for Shell
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Window {
    pub id: usize,
    pub name: String,
    pub panes: Vec<Pane>,
    pub active_pane: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pane {
    pub id: usize,
    pub content_type: ContentType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ContentType {
    About,
    Skills,
    Contact,
    Projects,
    Shell,
}

impl TmuxState {
    pub fn new() -> Self {
        Self {
            session_name: "yajatr's portfolio".to_string(),
            windows: vec![
                Window {
                    id: 0,
                    name: "info".to_string(),
                    panes: vec![
                        Pane { id: 0, content_type: ContentType::About },
                        Pane { id: 1, content_type: ContentType::Skills },
                        Pane { id: 2, content_type: ContentType::Contact },
                    ],
                    active_pane: 0,
                },
                Window {
                    id: 1,
                    name: "projects".to_string(),
                    panes: vec![
                        Pane { id: 0, content_type: ContentType::Projects },
                    ],
                    active_pane: 0,
                },
                Window {
                    id: 2,
                    name: "shell".to_string(),
                    panes: vec![
                        Pane { id: 0, content_type: ContentType::Shell },
                    ],
                    active_pane: 0,
                },
            ],
            active_window: 0,
            show_overview: false,
            overview_selection: 0,
            shell: Some(Shell::new()),
        }
    }
    
    pub fn next_window(&mut self) {
        self.active_window = (self.active_window + 1) % self.windows.len();
    }
    
    pub fn prev_window(&mut self) {
        if self.active_window == 0 {
            self.active_window = self.windows.len() - 1;
        } else {
            self.active_window -= 1;
        }
    }
    
    pub fn goto_window(&mut self, index: usize) {
        if index < self.windows.len() {
            self.active_window = index;
        }
    }
    
    pub fn next_pane(&mut self) {
        let window = &mut self.windows[self.active_window];
        window.active_pane = (window.active_pane + 1) % window.panes.len();
    }
    
    pub fn prev_pane(&mut self) {
        let window = &mut self.windows[self.active_window];
        if window.active_pane == 0 {
            window.active_pane = window.panes.len() - 1;
        } else {
            window.active_pane -= 1;
        }
    }
    
    pub fn toggle_overview(&mut self) {
        self.show_overview = !self.show_overview;
        if self.show_overview {
            self.overview_selection = self.active_window;
        }
    }
    
    pub fn overview_next(&mut self) {
        self.overview_selection = (self.overview_selection + 1) % self.windows.len();
    }
    
    pub fn overview_prev(&mut self) {
        if self.overview_selection == 0 {
            self.overview_selection = self.windows.len() - 1;
        } else {
            self.overview_selection -= 1;
        }
    }
    
    pub fn select_overview_window(&mut self) {
        self.active_window = self.overview_selection;
        self.show_overview = false;
    }
}