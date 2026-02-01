use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{window, KeyboardEvent};
use std::rc::Rc;
use std::cell::RefCell;
use crate::tmux::TmuxState;
use crate::renderer::{TerminalRenderer, RenderedLink};
use crate::tmux::ContentType;

pub struct KeyboardHandler {
    tmux_state: Rc<RefCell<TmuxState>>,
    renderer: Rc<TerminalRenderer>,
    rendered_links: Rc<RefCell<Vec<RenderedLink>>>,
    ctrl_pressed: Rc<RefCell<bool>>,
    last_key_was_ctrl_b: Rc<RefCell<bool>>,
}

impl KeyboardHandler {
    pub fn new(
        tmux_state: Rc<RefCell<TmuxState>>,
        renderer: Rc<TerminalRenderer>,
        rendered_links: Rc<RefCell<Vec<RenderedLink>>>,
    ) -> Self {
        Self {
            tmux_state,
            renderer,
            rendered_links,
            ctrl_pressed: Rc::new(RefCell::new(false)),
            last_key_was_ctrl_b: Rc::new(RefCell::new(false)),
        }
    }
    
    pub fn setup_listeners(&self) -> Result<(), JsValue> {
        let window = window().expect("no global window");
        let document = window.document().expect("no document");
        
        let tmux_state = self.tmux_state.clone();
        let renderer = self.renderer.clone();
        let rendered_links = self.rendered_links.clone();
        let ctrl_pressed = self.ctrl_pressed.clone();
        let last_key_was_ctrl_b = self.last_key_was_ctrl_b.clone();
        
        // Keydown handler
        let keydown_closure = Closure::wrap(Box::new(move |event: KeyboardEvent| {
            let key = event.key();
            
            // Handle Escape key FIRST
            if key == "Escape" {
                Self::handle_escape(&event, &tmux_state, &renderer, &rendered_links);
                return;
            }
            
            // Handle overview mode navigation
            if tmux_state.borrow().show_overview {
                Self::handle_overview_navigation(&key, &event, &tmux_state, &renderer, &rendered_links);
                return;
            }
            
            // Handle Control key state tracking
            if key == "Control" {
                *ctrl_pressed.borrow_mut() = true;
            }
            
            // Handle Ctrl+b prefix (BEFORE shell input) - use event.ctrl_key() instead of manual tracking
            if event.ctrl_key() && key.to_lowercase() == "b" {
                *last_key_was_ctrl_b.borrow_mut() = true;
                event.prevent_default();
                return;
            }
            
            // Handle tmux commands after Ctrl+b (BEFORE shell input)
            if *last_key_was_ctrl_b.borrow() {
                *last_key_was_ctrl_b.borrow_mut() = false;
                Self::handle_tmux_commands(&key, &event, &tmux_state, &renderer, &rendered_links);
                return;
            }
            
            // Handle shell input LAST (only if no other handlers caught it)
            if Self::handle_shell_input(&key, &event, &tmux_state, &renderer, &rendered_links) {
                return;
            }
        }) as Box<dyn FnMut(_)>);
        
        // Keyup handler
        let ctrl_pressed_up = self.ctrl_pressed.clone();
        let keyup_closure = Closure::wrap(Box::new(move |event: KeyboardEvent| {
            if event.key() == "Control" {
                *ctrl_pressed_up.borrow_mut() = false;
            }
        }) as Box<dyn FnMut(_)>);
        
        document.add_event_listener_with_callback("keydown", keydown_closure.as_ref().unchecked_ref())?;
        document.add_event_listener_with_callback("keyup", keyup_closure.as_ref().unchecked_ref())?;
        
        keydown_closure.forget();
        keyup_closure.forget();
        
        Ok(())
    }
    
    // Private helper methods
    
    fn handle_escape(
        event: &KeyboardEvent,
        tmux_state: &Rc<RefCell<TmuxState>>,
        renderer: &Rc<TerminalRenderer>,
        rendered_links: &Rc<RefCell<Vec<RenderedLink>>>,
    ) {
        let mut state = tmux_state.borrow_mut();
        if state.show_overview {
            state.show_overview = false;
            drop(state);
            Self::re_render(tmux_state, renderer, rendered_links);
            event.prevent_default();
        }
    }
    
    fn handle_overview_navigation(
        key: &str,
        event: &KeyboardEvent,
        tmux_state: &Rc<RefCell<TmuxState>>,
        renderer: &Rc<TerminalRenderer>,
        rendered_links: &Rc<RefCell<Vec<RenderedLink>>>,
    ) {
        match key {
            "ArrowDown" | "j" => {
                tmux_state.borrow_mut().overview_next();
                Self::re_render(tmux_state, renderer, rendered_links);
                event.prevent_default();
            }
            "ArrowUp" | "k" => {
                tmux_state.borrow_mut().overview_prev();
                Self::re_render(tmux_state, renderer, rendered_links);
                event.prevent_default();
            }
            "Enter" => {
                tmux_state.borrow_mut().select_overview_window();
                Self::re_render(tmux_state, renderer, rendered_links);
                event.prevent_default();
            }
            "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                if let Ok(index) = key.parse::<usize>() {
                    let mut state = tmux_state.borrow_mut();
                    state.goto_window(index);
                    state.show_overview = false;
                    drop(state);
                    Self::re_render(tmux_state, renderer, rendered_links);
                    event.prevent_default();
                }
            }
            _ => {}
        }
    }
    
    fn handle_tmux_commands(
        key: &str,
        event: &KeyboardEvent,
        tmux_state: &Rc<RefCell<TmuxState>>,
        renderer: &Rc<TerminalRenderer>,
        rendered_links: &Rc<RefCell<Vec<RenderedLink>>>,
    ) {
        match key {
            "n" => {
                tmux_state.borrow_mut().next_window();
                Self::re_render(tmux_state, renderer, rendered_links);
                event.prevent_default();
            }
            "p" => {
                tmux_state.borrow_mut().prev_window();
                Self::re_render(tmux_state, renderer, rendered_links);
                event.prevent_default();
            }
            "j" => {
                tmux_state.borrow_mut().next_pane();
                Self::re_render(tmux_state, renderer, rendered_links);
                event.prevent_default();
            }
            "k" => {
                tmux_state.borrow_mut().prev_pane();
                Self::re_render(tmux_state, renderer, rendered_links);
                event.prevent_default();
            }
            "w" => {
                tmux_state.borrow_mut().toggle_overview();
                Self::re_render(tmux_state, renderer, rendered_links);
                event.prevent_default();
            }
            "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
                if let Ok(index) = key.parse::<usize>() {
                    tmux_state.borrow_mut().goto_window(index);
                    Self::re_render(tmux_state, renderer, rendered_links);
                    event.prevent_default();
                }
            }
            _ => {}
        }
    }
    
    fn handle_shell_input(
        key: &str,
        event: &KeyboardEvent,
        tmux_state: &Rc<RefCell<TmuxState>>,
        renderer: &Rc<TerminalRenderer>,
        rendered_links: &Rc<RefCell<Vec<RenderedLink>>>,
    ) -> bool {
        let mut state = tmux_state.borrow_mut();
        
        // Check if we're in a shell pane
        let active_window = &state.windows[state.active_window];
        let active_pane = &active_window.panes[active_window.active_pane];
        
        if !matches!(active_pane.content_type, ContentType::Shell) {
            return false;
        }
        
        // Don't capture Ctrl+b (tmux prefix) - let it pass through
        if event.ctrl_key() && key.to_lowercase() == "b" {
            return false;
        }
        
        // Don't capture any Ctrl key combinations (except Ctrl+C, Ctrl+D which we might handle later)
        if event.ctrl_key() || event.alt_key() || event.meta_key() {
            return false;
        }
        
        if let Some(shell) = &mut state.shell {
            match key {
                "Enter" => {
                    shell.execute();
                    drop(state);
                    Self::re_render(tmux_state, renderer, rendered_links);
                    event.prevent_default();
                    return true;
                }
                "Backspace" => {
                    shell.backspace();
                    drop(state);
                    Self::re_render(tmux_state, renderer, rendered_links);
                    event.prevent_default();
                    return true;
                }
                "ArrowUp" => {
                    shell.history_up();
                    drop(state);
                    Self::re_render(tmux_state, renderer, rendered_links);
                    event.prevent_default();
                    return true;
                }
                "ArrowDown" => {
                    shell.history_down();
                    drop(state);
                    Self::re_render(tmux_state, renderer, rendered_links);
                    event.prevent_default();
                    return true;
                }
                _ if key.len() == 1 => {
                    shell.add_char(key.chars().next().unwrap());
                    drop(state);
                    Self::re_render(tmux_state, renderer, rendered_links);
                    event.prevent_default();
                    return true;
                }
                _ => {}
            }
        }
        
        false
    }
    
    fn re_render(
        tmux_state: &Rc<RefCell<TmuxState>>,
        renderer: &Rc<TerminalRenderer>,
        rendered_links: &Rc<RefCell<Vec<RenderedLink>>>,
    ) {
        if let Ok(links) = renderer.render(&tmux_state.borrow()) {
            *rendered_links.borrow_mut() = links;
        }
    }
}