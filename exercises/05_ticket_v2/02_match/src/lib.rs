// 学习笔记：docs/05_ticket_v2/02_match/learning.md
// 测试命令： cargo test --manifest-path exercises/05_ticket_v2/02_match/Cargo.toml

use crate::Shape::Circle;


/*
match语句让你能把Rust值与一系列模式进行比较。你可以把它想象成类型级别的if。
如果status是Done变体，执行第一块代码；如果是InProgress或Todo变体，则执行第二块代码。

这里的关键点在于match是完备的。你必须处理所有枚举变体。如果你遗漏了某个变体，Rust会在编译时阻止你并报错。

如果你不关心一个或多个变体，可以使用_模式作为通配符：
match status {
    Status::Done => true,
    _ => false
}
_模式匹配所有之前模式未匹配到的情况。


*/
enum Shape {
    Circle,
    Square,
    Rectangle,
    Triangle,
    Pentagon,
}

impl Shape {
    // TODO: Implement the `n_sides` method using a `match`.
    pub fn n_sides(&self) -> u8 {
        match self {
            Shape::Circle => 0,
            Shape::Square | Shape::Rectangle => 4,
            Shape::Triangle => 3,
            Shape::Pentagon => 5,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_circle() {
        assert_eq!(Shape::Circle.n_sides(), 0);
    }

    #[test]
    fn test_square() {
        assert_eq!(Shape::Square.n_sides(), 4);
    }

    #[test]
    fn test_rectangle() {
        assert_eq!(Shape::Rectangle.n_sides(), 4);
    }

    #[test]
    fn test_triangle() {
        assert_eq!(Shape::Triangle.n_sides(), 3);
    }

    #[test]
    fn test_pentagon() {
        assert_eq!(Shape::Pentagon.n_sides(), 5);
    }
}
