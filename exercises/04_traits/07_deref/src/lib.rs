// 学习笔记：docs/04_traits/07_deref/learning.md
// 测试命令： cargo test --manifest-path exercises/04_traits/07_deref/Cargo.toml


/*

pub fn title(&self) -> &str {
    &self.title
}
self.title 是一个 String  -> &self.title 是一个 &String -> 修改后的 title 方法输出的却是 &str  -> 不匹配却可以编译通过？


Deref 特性是名为解引用强制（deref 强制）这一语言特性的背后机制。该特性在标准库的 std::ops 模块中定义：
// 我暂时简化了定义。
pub trait Deref {
    type Target;

    fn deref(&self) -> &Self::Target;
}
type Target 是一个关联类型，它是实现特质时必须指定的具体类型占位符。
通过为类型 T 实现 Deref<Target = U>，你实际上是告诉编译器 &T 和 &U 在某种程度上可以互换。具体而言，你会得到以下行为：
- 对 T 的引用会被隐式转换为对 U 的引用（即 &T 变为 &U）
- 你可以对 &T 调用所有在 U 上定义的接受 &self 作为输入的方法。

String 通过 Target = str 实现了 Deref：
impl Deref for String {
    type Target = str;

    fn deref(&self) -> &str {
        // [...]
    }
}


解引用强制是一个强大的特性，但也可能导致混淆。自动类型转换会使代码更难读且难以理解。如果同一名称的方法既定义在 T 上也在 U 上，到底会调用哪个？


*/


// TODO: whenever `title` and `description` are returned via their accessor methods, they
//   should be normalized—i.e. leading and trailing whitespace should be removed.
//   There is a method in Rust's standard library that can help with this, but you won't
//   find it in the documentation for `String`.
//   Can you figure out where it is defined and how to use it?

pub struct Ticket {
    title: String,
    description: String,
    status: String,
}

/*
考虑一个问题：
pub fn trim(&self) -> &str

trim的入参是&self，但是` self.title`是String类型，为什么可以直接调用？
因为 Rust 的 . 方法调用语法会自动借用接收者，不要求你手动写 &。遇到需要的方法时，还会自动解引用来查找

impl Ticket {
    fn status(&self) -> &str {
        &self.status
    }
}
let ticket = /* ... */;
ticket.status();
虽然 ticket 是 Ticket，而方法接收的是 &Ticket，你仍然可以写：ticket.status()
编译器会自动借用它，可以理解为：Ticket::status(&ticket)

不会因为点号左边是一个值，就一定按值传递；接收方式由方法的 self 参数决定。




*/
impl Ticket {
    pub fn title(&self) -> &str {
        self.title.trim()
    }

    pub fn description(&self) -> &str {
        self.description.trim()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalization() {
        let ticket = Ticket {
            title: "   A title ".to_string(),
            description: " A description   ".to_string(),
            status: "To-Do".to_string(),
        };

        assert_eq!("A title", ticket.title());
        assert_eq!("A description", ticket.description());
    }
}
