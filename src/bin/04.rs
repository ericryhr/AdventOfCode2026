advent_of_code::solution!(4);

pub fn check_slice(slice: &str, barcode: &str) -> bool {
    let mut my_slice = slice.to_owned();
    for i in (my_slice.len()..barcode.len()).step_by(my_slice.len()) {
        // Check each character of the slice. If one is ? assign it
        for j in 0..my_slice.len() {
            // Exit if slice overflows
            if i + j >= barcode.len() {
                break;
            }
            if barcode.chars().nth(i + j) != my_slice.chars().nth(j)
                && barcode.chars().nth(i + j).unwrap() != '?'
            {
                if my_slice.chars().nth(j).unwrap() == '?' {
                    my_slice.replace_range(j..=j, &barcode.chars().nth(i + j).unwrap().to_string());
                } else {
                    return false;
                }
            }
        }
    }

    return true;
}

pub fn analyze_barcode(barcode: &str) -> u64 {
    // Check all slices up to n for match accross
    for i in 1..=barcode.len() {
        let slice = &barcode[..i];
        if check_slice(slice, barcode) {
            return i as u64;
        }
    }

    println!("Something wrong");
    return 0;
}

pub fn part_one(input: &str) -> Option<u64> {
    let barcodes: Vec<&str> = input.trim().lines().collect();
    let mut result = 0;

    for barcode in barcodes {
        let analysis = analyze_barcode(barcode);
        result += analysis;
    }

    return Some(result);
}

pub fn part_two(input: &str) -> Option<u64> {
    let barcodes: Vec<&str> = input.trim().lines().collect();
    let barcode = barcodes.join("");
    let result = analyze_barcode(barcode.as_str());

    return Some(result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}
