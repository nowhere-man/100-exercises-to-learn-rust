// 学习笔记：docs/05_ticket_v2/06_fallibility/learning.md
// 测试命令： cargo test --manifest-path exercises/05_ticket_v2/06_fallibility/Cargo.toml


/*
Result类型是Rust处理错误的主要机制。

Result类型是标准库中定义的一个枚举：
enum Result<T, E> {
    Ok(T),
    Err(E),
}
它有两个变体：
    Ok(T)：表示成功执行的操作，包含操作的输出T。
    Err(E)：表示失败的操作，包含发生的错误E。
Ok和Err都是泛型，允许你为成功和错误情况指定自己的类型。

Rust中的可恢复错误以值的形式表示。它们只是一个类型的实例，像任何其他值一样被传递和操作。

异常创建了一个难以推理的独立控制流路径。仅凭函数签名，你无法知道它是否会抛出异常。仅凭函数签名，你也无法知道它会抛出哪种异常类型。你必须阅读函数的文档或查看其实现才能了解。
异常处理逻辑的局部性很差：抛出异常的代码与捕获它的代码相距甚远，两者之间没有直接联系.

Rust通过Result强制你在函数签名中编码失败的可能性。如果一个函数可能失败（并且你想让调用者有机会处理错误），它必须返回一个Result。

// 仅凭签名，你就能知道这个函数可能会失败。
// 你还可以检查`ParseIntError`以了解可能出现的失败类型。
fn parse_int(s: &str) -> Result<i32, ParseIntError> {
    // ...
}
这就是Result的最大优势：它使失败显式化。

但是，请记住，恐慌依然存在。它们没有被类型系统跟踪，就像其他语言中的异常一样。但它们用于不可恢复的错误，应谨慎使用。
*/

// TODO: Convert the `Ticket::new` method to return a `Result` instead of panicking.
//   Use `String` as the error type.

#[derive(Debug, PartialEq)]
struct Ticket {
    title: String,
    description: String,
    status: Status,
}

#[derive(Debug, PartialEq)]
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

        return Ok(Ticket {
            title,
            description,
            status,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{overly_long_description, overly_long_title, valid_description, valid_title};

    #[test]
    fn title_cannot_be_empty() {
        let error = Ticket::new("".into(), valid_description(), Status::ToDo).unwrap_err();
        assert_eq!(error, "Title cannot be empty");
    }

    #[test]
    fn description_cannot_be_empty() {
        let error = Ticket::new(valid_title(), "".into(), Status::ToDo).unwrap_err();
        assert_eq!(error, "Description cannot be empty");
    }

    #[test]
    fn title_cannot_be_longer_than_fifty_chars() {
        let error =
            Ticket::new(overly_long_title(), valid_description(), Status::ToDo).unwrap_err();
        assert_eq!(error, "Title cannot be longer than 50 bytes");
    }

    #[test]
    fn description_cannot_be_longer_than_500_chars() {
        let error =
            Ticket::new(valid_title(), overly_long_description(), Status::ToDo).unwrap_err();
        assert_eq!(error, "Description cannot be longer than 500 bytes");
    }
}
