use ellipse::Ellipse;
const THREE_DOT_LEN: usize = 3;

pub fn get_column_string(text: &str, width: usize) -> String {
    // compare with to len TODO
    let len = text.len();

    match len.cmp(&width) {
        std::cmp::Ordering::Equal => text.to_owned(),
        std::cmp::Ordering::Less => {
            let mut padded_string = text.to_owned();
            let pad_len = width - len;
            for _ in 0..pad_len {
                padded_string.push(' ');
            }
            padded_string
        }
        std::cmp::Ordering::Greater => {
            if 0 == width {
                return "".to_owned();
            } else if 1 == width {
                return ".".to_owned();
            } else if 2 == width {
                return "..".to_owned();
            } else if 3 == width {
                return "...".to_owned();
            } else {
                let truncted = String::from(text.truncate_ellipse(width - THREE_DOT_LEN));
                truncted
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_column_string() {
        let text1 = "";
        let text2 = "test";
        let text3 = "testme";
        let text4 = "testmetest";

        let width = 0;

        assert_eq!(get_column_string(text4, width), "".to_owned());

        let width = 1;

        assert_eq!(get_column_string(text4, width), ".".to_owned());

        let width = 2;

        assert_eq!(get_column_string(text4, width), "..".to_owned());

        let width = 3;

        assert_eq!(get_column_string(text4, width), "...".to_owned());

        let width = 4;

        assert_eq!(get_column_string(text4, width), "t...".to_owned());

        let width = 6;

        assert_eq!(get_column_string(text1, width), "      ".to_owned());
        assert_eq!(get_column_string(text2, width), "test  ".to_owned());
        assert_eq!(get_column_string(text3, width), "testme".to_owned());
        assert_eq!(get_column_string(text4, width), "tes...".to_owned());
    }
}
