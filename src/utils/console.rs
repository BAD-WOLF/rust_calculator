use std::io::Write;

pub struct Console<'a> {
    title: &'a str,
}

impl<'a> Console<'a> {
    pub fn new(title: &'a str) -> Self {
        Console { title }
    }

    pub fn get_type<T>(&self, _: &T) -> &'static str {
        std::any::type_name::<T>().rsplit("::").next().unwrap()
    }

    pub fn clear_term(&self) -> () {
        let esc: char = 27 as char;
        println!("{esc}c {}", esc);
    }

    pub fn title(&self) -> () {
        let title_chars: usize = self.title.chars().count();
        let show_chars: usize = (title_chars + 40) - title_chars;
        let repeat_result: String = "=".repeat(show_chars);
        println!("{repeat_result}");
        print!("{:+^40}\n", self.title);
        println!("{repeat_result}");
    }

    pub fn read_numbers(&self, msg: &str) -> Vec<i32> {
        let mut console_line = String::new();
        let mut parts: Vec<String> = vec![];
        let mut error = true;

        Self::read_line_while_error(&mut console_line, &mut parts, msg, &mut error);

        if parts.len() >= 2 {
            if let Some(nums) = Self::parse_vec_i32(&parts) {
                return nums;
            } else {
                println!("invalid numbers, try again! (e.g.: 1,2)");
                return self.read_numbers(msg);
            }
        }

        let first_str = parts[0].clone();
        let prompt2 = Self::read_second_number(&mut console_line, &mut parts, &mut error);

        loop {
            print!("{prompt2}");
            std::io::stdout().flush().unwrap();

            console_line.clear();
            std::io::stdin().read_line(&mut console_line).unwrap();

            parts = console_line
                .split(',')
                .map(|x| x.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();

            if parts.len() != 1 {
                println!("please provide exactly one number (e.g.: 2)");
                continue;
            }

            match (first_str.parse::<i32>(), parts[0].parse::<i32>()) {
                (Ok(a), Ok(b)) => return vec![a, b],
                _ => {
                    println!("invalid number(s), try again!");
                    continue;
                }
            }
        }
    }

    fn read_line_while_error(
        console_line: &mut String,
        parts: &mut Vec<String>,
        msg: &str,
        error: &mut bool,
    ) {
        loop {
            print!("{msg}");
            std::io::stdout().flush().unwrap();

            console_line.clear();
            std::io::stdin().read_line(console_line).unwrap();

            *parts = console_line
                .split(',')
                .map(|x| x.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();

            if parts.is_empty() {
                *error = true;
                println!("u dont give me nothing, try again plz!");
                continue;
            } else {
                *error = false;
                break;
            }
        }
    }

    fn read_second_number(
        console_line: &mut String,
        parts: &mut Vec<String>,
        error: &mut bool,
    ) -> &'static str {
        if parts.is_empty() {
            *error = true;
            return "u dont give me nothing, try again plz! >> ";
        }

        *parts = console_line
            .split(',')
            .map(|x: &str| x.trim().to_string())
            .collect();

        return "u give me just one number, so i want the second number in next time\n\
        now only one number plzz (e.g: 2) >> "
    }

    fn parse_vec_i32(parts: &Vec<String>) -> Option<Vec<i32>> {
        let mut out = Vec::with_capacity(parts.len());
        for s in parts {
            if s.is_empty() {
                return None;
            }
            match s.parse::<i32>() {
                Ok(v) => out.push(v),
                Err(_) => return None,
            }
        }
        Some(out)
    }
}
