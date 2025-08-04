pub fn get_diamond(c: char) -> Vec<String> {
    let mut result = Vec::new();
    let max = c as u8 - b'A';

    let build_line = |i: u8| -> String {
        let ch = (b'A' + i) as char;
        let outer_spaces = (max - i) as usize;
        let inner_spaces = if i == 0 { 0 } else { (2 * i - 1) as usize };

        let mut line = String::new();
        line.push_str(&" ".repeat(outer_spaces));
        line.push(ch);
        if inner_spaces > 0 {
            line.push_str(&" ".repeat(inner_spaces));
            line.push(ch);
        }
        line.push_str(&" ".repeat(outer_spaces));
        line
    };

    for i in 0..=max {
        result.push(build_line(i));
    }

    for i in (0..max).rev() {
        result.push(build_line(i));
    }

    result
}
