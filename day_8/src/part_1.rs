use std::fs;

use crate::common;

pub fn sol(filename: &str) -> String {
    let file_content = fs::read_to_string(filename).expect("File reading error");

    let Some(mut pwd) = common::Pwd::from_str(&file_content) else {
        return "Error while parsing file".to_string();
    };

    pwd.read_password().to_string()
}
