// 学习笔记：docs/05_ticket_v2/07_unwrap/learning.md
// 测试命令： cargo test --manifest-path exercises/05_ticket_v2/07_unwrap/Cargo.toml

/*
与异常不同，Rust的Result迫使你在调用地点显式处理错误。如果你调用一个返回Result的函数，Rust不允许你隐式忽略错误情况。
fn parse_int(s: &str) -> Result<i32, ParseIntError> {
    // ...
}

// 这将无法编译：我们没有处理错误情况。
// 我们必须使用`match`或`Result`提供的组合子之一来“解包”成功值或处理错误。
let number = parse_int("42") + 2;

当你调用返回Result的函数时，你有两个主要选择：

    1. 如果操作失败，则恐慌。 这通常使用unwrap或expect方法完成。

        // 如果`parse_int`返回`Err`则恐慌。
        let number = parse_int("42").unwrap();
        // `expect`允许你指定自定义的恐慌信息。
        let number = parse_int("42").expect("解析整数失败");

    2. 使用match表达式解构Result以显式处理错误情况。

        match parse_int("42") {
            Ok(number) => println!("解析的数字: {}", number),
            Err(err) => eprintln!("错误: {}", err),
        }

*/

// TODO: `easy_ticket` should panic when the title is invalid.
//   When the description is invalid, instead, it should use a default description:
//   "Description not provided".
fn easy_ticket(title: String, description: String, status: Status) -> Ticket {
    match Ticket::new(title.clone(), description.clone(), status.clone()) {
        Ok(ticket) => ticket,
        Err(error)  => {
            if error.starts_with("Title") {
                panic!("{}", error);
            }
            Ticket {
                title,
                description: "Description not provided".to_string(),
                status,
            }
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
struct Ticket {
    title: String,
    description: String,
    status: Status,
}

#[derive(Debug, PartialEq, Clone)]
enum Status {
    ToDo,
    InProgress { assigned_to: String },
    Done,
}

impl Ticket {
    pub fn new(title: String, description: String, status: Status) -> Result<Ticket, String> {
        if title.is_empty() {
            return Err("Title cannot be empty".to_string());
        }
        if title.len() > 50 {
            return Err("Title cannot be longer than 50 bytes".to_string());
        }
        if description.is_empty() {
            return Err("Description cannot be empty".to_string());
        }
        if description.len() > 500 {
            return Err("Description cannot be longer than 500 bytes".to_string());
        }

        Ok(Ticket {
            title,
            description,
            status,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{overly_long_description, overly_long_title, valid_description, valid_title};

    #[test]
    #[should_panic(expected = "Title cannot be empty")]
    fn title_cannot_be_empty() {
        easy_ticket("".into(), valid_description(), Status::ToDo);
    }

    #[test]
    fn template_description_is_used_if_empty() {
        let ticket = easy_ticket(valid_title(), "".into(), Status::ToDo);
        assert_eq!(ticket.description, "Description not provided");
    }

    #[test]
    #[should_panic(expected = "Title cannot be longer than 50 bytes")]
    fn title_cannot_be_longer_than_fifty_chars() {
        easy_ticket(overly_long_title(), valid_description(), Status::ToDo);
    }

    #[test]
    fn template_description_is_used_if_too_long() {
        let ticket = easy_ticket(valid_title(), overly_long_description(), Status::ToDo);
        assert_eq!(ticket.description, "Description not provided");
    }
}
