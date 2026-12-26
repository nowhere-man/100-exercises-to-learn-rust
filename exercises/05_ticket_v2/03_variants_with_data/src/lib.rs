// 学习笔记：docs/05_ticket_v2/03_variants_with_data/learning.md
// 测试命令： cargo test --manifest-path exercises/05_ticket_v2/03_variants_with_data/Cargo.toml

/*
Rust的枚举可以更进一步。我们可以在每个变体附加数据。

假设我们想存储当前正在处理Ticket的人的名字。只有当票证处于进行中状态时，我们才有此信息。对于待办或已完成的票证则不会有此信息。我们可以通过在InProgress变体上附加一个String字段来模拟这个模型：

enum Status {
    ToDo,
    InProgress {
        assigned_to: String,
    },
    Done,
}
InProgress现在变成了一个类似结构体的变体。语法实际上反映了我们定义结构体时使用的语法——只是作为变体“内联”在枚举中。

如果我们尝试访问Status实例上的assigned_to，编译器会阻止我们：no field `assigned_to` on type `Status`

assigned_to是特定于变体的，不是所有Status实例都可用。要访问assigned_to，我们需要使用模式匹配：

match status {
    Status::InProgress { assigned_to } => {
        println!("Assigned to: {}", assigned_to);
    },
    Status::ToDo | Status::Done => {
        println!("Done");
    }
}

在匹配模式Status::InProgress { assigned_to }中，assigned_to是一个绑定。

我们正在解构Status::InProgress变体并将assigned_to字段绑定到一个新变量，也称为assigned_to。可以将字段绑定到一个不同的变量名：

match status {
    Status::InProgress { assigned_to: person } => {
        println!("Assigned to: {}", person);
    },
    Status::ToDo | Status::Done => {
        println!("Done");
    }
}

*/


// TODO: Implement `Ticket::assigned_to`.
//  Return the name of the person assigned to the ticket, if the ticket is in progress.
//  Panic otherwise.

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
    pub fn new(title: String, description: String, status: Status) -> Ticket {
        if title.is_empty() {
            panic!("Title cannot be empty");
        }
        if title.len() > 50 {
            panic!("Title cannot be longer than 50 bytes");
        }
        if description.is_empty() {
            panic!("Description cannot be empty");
        }
        if description.len() > 500 {
            panic!("Description cannot be longer than 500 bytes");
        }

        Ticket {
            title,
            description,
            status,
        }
    }
    pub fn assigned_to(&self) -> &str {
        match &self.status { // 注意是&status， 如果是status，会移动status，导致后续
            Status::Done | Status::ToDo => {
                panic!("Only `In-Progress` tickets can be assigned to someone")
            },
            Status::InProgress { assigned_to } => {
                assigned_to.as_str()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{valid_description, valid_title};

    #[test]
    #[should_panic(expected = "Only `In-Progress` tickets can be assigned to someone")]
    fn test_todo() {
        let ticket = Ticket::new(valid_title(), valid_description(), Status::ToDo);
        ticket.assigned_to();
    }

    #[test]
    #[should_panic(expected = "Only `In-Progress` tickets can be assigned to someone")]
    fn test_done() {
        let ticket = Ticket::new(valid_title(), valid_description(), Status::Done);
        ticket.assigned_to();
    }

    #[test]
    fn test_in_progress() {
        let ticket = Ticket::new(
            valid_title(),
            valid_description(),
            Status::InProgress {
                assigned_to: "Alice".to_string(),
            },
        );
        assert_eq!(ticket.assigned_to(), "Alice");
    }
}
