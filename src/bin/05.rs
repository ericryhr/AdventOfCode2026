use std::collections::HashSet;

use regex::regex;

enum ButtonType {
    ADD,
    MUL,
    DIV,
    TURN,
    OCT,
    BKSP,
}

pub struct Button {
    button_type: ButtonType,
    value: u64,
    turn_old: String,
    turn_new: String,
}

pub trait Action {
    fn press_1(&self, current_val: u64) -> u64;
    fn press_2(&self, current_val: u64) -> u64;
}

impl Action for Button {
    fn press_1(&self, current_val: u64) -> u64 {
        return match self.button_type {
            ButtonType::ADD => current_val * 10 + self.value,
            ButtonType::MUL => current_val * self.value,
            ButtonType::DIV => current_val / self.value,
            ButtonType::TURN => current_val
                .to_string()
                .replace(self.turn_old.as_str(), self.turn_new.as_str())
                .parse::<u64>()
                .unwrap(),
            ButtonType::OCT => format!("{:o}", current_val).parse::<u64>().unwrap(),
            ButtonType::BKSP => current_val / 10,
        };
    }

    fn press_2(&self, current_val: u64) -> u64 {
        let new_val = match self.button_type {
            ButtonType::ADD => current_val * 10 + self.value,
            ButtonType::MUL => current_val * self.value,
            ButtonType::DIV => current_val / self.value,
            ButtonType::TURN => current_val
                .to_string()
                .replace(self.turn_old.as_str(), self.turn_new.as_str())
                .parse::<u64>()
                .unwrap(),
            ButtonType::OCT => format!("{:o}", current_val).parse::<u64>().unwrap(),
            ButtonType::BKSP => current_val / 10,
        };

        if new_val < 10000 {
            return new_val;
        } else {
            return current_val;
        }
    }
}

advent_of_code::solution!(5);

pub fn classify_button(input: &str) -> Button {
    if let Some(caps) = regex!(r"\[([0-9])\]").captures(input) {
        return Button {
            button_type: ButtonType::ADD,
            value: caps[1].parse::<u64>().unwrap(),
            turn_old: "0".to_string(),
            turn_new: "0".to_string(),
        };
    } else if let Some(caps) = regex!(r"\[\*([0-9])\]").captures(input) {
        return Button {
            button_type: ButtonType::MUL,
            value: caps[1].parse::<u64>().unwrap(),
            turn_old: "0".to_string(),
            turn_new: "0".to_string(),
        };
    } else if let Some(caps) = regex!(r"\[\/([0-9])\]").captures(input) {
        return Button {
            button_type: ButtonType::DIV,
            value: caps[1].parse::<u64>().unwrap(),
            turn_old: "0".to_string(),
            turn_new: "0".to_string(),
        };
    } else if let Some(caps) = regex!(r"\[([0-9])->([0-9])\]").captures(input) {
        return Button {
            button_type: ButtonType::TURN,
            value: 0,
            turn_old: caps[1].to_string(),
            turn_new: caps[2].to_string(),
        };
    } else if let Some(_) = regex!(r"\[oct\]").captures(input) {
        return Button {
            button_type: ButtonType::OCT,
            value: 0,
            turn_old: "0".to_string(),
            turn_new: "0".to_string(),
        };
    } else if let Some(_) = regex!(r"\[bksp\]").captures(input) {
        return Button {
            button_type: ButtonType::BKSP,
            value: 0,
            turn_old: "0".to_string(),
            turn_new: "0".to_string(),
        };
    }

    println!("Should never reach here!");
    return Button {
        button_type: ButtonType::BKSP,
        value: 0,
        turn_old: "0".to_string(),
        turn_new: "0".to_string(),
    };
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons_raw: Vec<&str> = input.trim().split(" ").collect();
    let buttons: Vec<Button> = buttons_raw.iter().map(|b| classify_button(b)).collect();

    let mut possible: HashSet<u64> = HashSet::from([0]);
    for _ in 0..3 {
        for pos in possible.iter().cloned().collect::<Vec<u64>>() {
            for button in &buttons {
                possible.insert(button.press_1(pos));
            }
        }
    }

    let result = possible.iter().sum();

    return Some(result);
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons_raw: Vec<&str> = input.trim().split(" ").collect();
    let buttons: Vec<Button> = buttons_raw.iter().map(|b| classify_button(b)).collect();

    let mut possible: HashSet<u64> = HashSet::from([0]);
    loop {
        let current_possible = possible.iter().cloned().collect::<Vec<u64>>();
        for pos in &current_possible {
            for button in &buttons {
                possible.insert(button.press_2(*pos));
            }
        }

        // No new additions, end
        if current_possible.len() == possible.len() {
            break;
        }
    }

    let result = possible.iter().sum();

    return Some(result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
