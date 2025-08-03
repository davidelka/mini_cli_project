mod db;
mod io_utils;
mod models;
mod navigators;
mod ui;

use core::error;
use std::rc::Rc;

use db::*;
use io_utils::*;
use navigators::*;

use crate::{models::Action, ui::Page};

fn main() {
    // TODO: create database and navigator
    let db = Rc::new(JiraDatabase::new("./data/db.json".to_owned()));
    let mut navigator = Navigator::new(Rc::clone(&db));

    loop {
        clearscreen::clear().unwrap();

        // TODO: implement the following functionality:
        // 1. get current page from navigator. If there is no current page exit the loop.
        // 2. render page
        // 3. get user input
        // 4. pass input to page's input handler
        // 5. if the page's input handler returns an action let the navigator process the action
        if let Some(c_page) = navigator.get_current_page() {
            if let Err(error) = c_page.draw_page() {
                println!(
                    "Error rendering page: {}\nPress any key to continue...",
                    error
                );
                wait_for_key_press();
            };

            let input = get_user_input();
            let responce = c_page.handle_input(&input);

            match c_page.handle_input(input.trim()) {
                Err(error) => {
                    println!(
                        "Error handeling input: {}\nPress any key to continue...",
                        error
                    );
                    wait_for_key_press();
                }
                Ok(action) => {
                    if let Some(action) = action {
                        if let Err(error) = navigator.handle_action(action) {
                            println!(
                                "Error handeling action: {}\nPress any key to continue...",
                                error
                            );
                            wait_for_key_press();
                        }
                    }
                }
            }
        } else {
            break;
        }
    }
}
