// 学习笔记：docs/05_ticket_v2/04_if_let/learning.md
// 测试命令： cargo test --manifest-path exercises/05_ticket_v2/04_if_let/Cargo.toml
/*

if let构造允许你仅匹配枚举的一个变体，而不必处理所有其他变体。

impl Ticket {
    pub fn assigned_to(&self) -> &str {
        if let Status::InProgress { assigned_to } = &self.status {
            assigned_to
        } else {
            panic!("Only `In-Progress` tickets can be assigned to someone");
        }
    }
}
等价于
match &self.status {
    Status::InProgress { assigned_to } => assigned_to.as_str(),
    _ => panic!("Not in progress"),
}

也可以使用let/else构造
impl Ticket {
    pub fn assigned_to(&self) -> &str {
        let Status::InProgress { assigned_to } = &self.status else {
            panic!("Only `In-Progress` tickets can be assigned to someone");
        };
        assigned_to
    }
}

它允许你分配解构后的变量，而不会引起任何“向右偏移”，即变量在与其前面代码相同缩进级别被赋值。

if let和let/else都是惯用的Rust构造。根据需要使用它们来提高代码的可读性，但不要过度：当你需要时，match总是在那里。



*/
enum Shape {
    Circle { radius: f64 },
    Square { border: f64 },
    Rectangle { width: f64, height: f64 },
}

impl Shape {
    // TODO: Implement the `radius` method using
    //  either an `if let` or a `let/else`.
    pub fn radius(&self) -> f64 {
        // if let Shape::Circle { radius } = self {  // self 的类型是 &Shape，已经是引用，不需要再加 &。
        //     *radius
        // } else {
        //     panic!("Only Circale has radius.")
        // }

        // 尝试匹配圆并绑定半径；如果不是圆，就执行 else。匹配成功则继续执行后面的代码。
        let Shape::Circle { radius } = self else {
            panic!("Only Circale has radius.")
        };
        *radius
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_circle() {
        let _ = Shape::Circle { radius: 1.0 }.radius();
    }

    #[test]
    #[should_panic]
    fn test_square() {
        let _ = Shape::Square { border: 1.0 }.radius();
    }

    #[test]
    #[should_panic]
    fn test_rectangle() {
        let _ = Shape::Rectangle {
            width: 1.0,
            height: 2.0,
        }
        .radius();
    }
}
