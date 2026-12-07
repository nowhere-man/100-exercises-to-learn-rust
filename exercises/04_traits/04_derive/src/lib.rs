// 学习笔记：docs/04_traits/04_derive/learning.md
// 测试命令： cargo test --manifest-path exercises/04_traits/04_derive/Cargo.toml

/*
实现PartialEq对于Ticket来说有点繁琐，你不得不手动比较结构体中的每一个字段。
而且，这种实现方式很脆弱：如果结构体的定义发生变化（比如添加了一个新字段），你还得记得更新PartialEq的实现。

为了降低风险，你可以使用解构来将结构体分解为各个字段：
impl PartialEq for Ticket {
    fn eq(&self, other: &Self) -> bool {
        let Ticket {
            title,
            description,
            status,
        } = self;
    }
}
如果Ticket的定义发生了变化，编译器将会报错，提示你的解构不再全面。你也可以重命名结构体字段，以避免变量遮蔽：
impl PartialEq for Ticket {
    fn eq(&self, other: &Self) -> bool {
        let Ticket {
            title,
            description,
            status,
        } = self;
        let Ticket {
            title: other_title,
            description: other_description,
            status: other_status,
        } = other;
    }
}
解构是一个有用的编程模式，但还有一种更便捷的方式：派生宏（derive macros）。

Rust的宏是代码生成器。它们根据你提供的输入生成新的Rust代码，这段生成的代码随后会与程序的其他部分一起被编译。有些宏是内置在Rust标准库中的，但你也可以编写自己的宏

派生宏是Rust宏的一种特殊形式。它作为属性放在结构体定义的顶部。
#[derive(PartialEq)]
struct Ticket {
    title: String,
    description: String,
    status: String,
}
派生宏用于自动为自定义类型实现一些常见（且显而易见）的特质。在上面的例子中，PartialEq特质自动为Ticket实现。

如果你展开这个宏，会看到生成的代码在功能上等同于你手动编写的代码，尽管读起来可能稍显复杂：
#[automatically_derived]
impl ::core::cmp::PartialEq for Ticket {
    #[inline]
    fn eq(&self, other: &Ticket) -> bool {
        self.title == other.title && self.description == other.description
            && self.status == other.status
    }
}
编译器会在可能的情况下提示你使用派生特质。


*/



// TODO: A (derivable) trait implementation is missing for this exercise to compile successfully.
//   Fix it!
//
// # `Debug` primer
//
// `Debug` returns a representation of a Rust type that's suitable for debugging (hence the name).
// `assert_eq!` requires `Ticket` to implement `Debug` because, when the assertion fails, it tries to
// print both sides of the comparison to the terminal.
// If the compared type doesn't implement `Debug`, it doesn't know how to represent them!

use std::fmt::Debug;

//#[derive(PartialEq,Debug)]
struct Ticket {
    title: String,
    description: String,
    status: String,
}

impl PartialEq for Ticket {
    fn eq(&self, other: &Self) -> bool {
        self.title == other.title && self.description == other.description && self.status == other.status
    }

    fn ne(&self, other: &Self) -> bool {
        !self.eq(other)
    }
}

impl Debug for Ticket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ticket")
         .field("title", &self.title)
         .field("description", &self.description)
         .field("status", &self.status)
         .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_partial_eq() {
        let title = "title";
        let description = "description";
        let status = "To-Do";
        let ticket1 = Ticket {
            title: title.to_string(),
            description: description.to_string(),
            status: status.to_string(),
        };
        let ticket2 = Ticket {
            title: title.to_string(),
            description: description.to_string(),
            status: status.to_string(),
        };
        assert_eq!(ticket1, ticket2);//assert_eq!和assert_ne!宏除了要比较，还要在断言失败时输出两边的值，因此要求 Ticket 同时实现 Debug——用于生成调试输出的 trait。
    }

    #[test]
    fn test_description_not_matching() {
        let title = "title";
        let status = "To-Do";
        let ticket1 = Ticket {
            title: title.to_string(),
            description: "description".to_string(),
            status: status.to_string(),
        };
        let ticket2 = Ticket {
            title: title.to_string(),
            description: "description2".to_string(),
            status: status.to_string(),
        };
        assert_ne!(ticket1, ticket2);
    }

    #[test]
    fn test_title_not_matching() {
        let status = "To-Do";
        let description = "description";
        let ticket1 = Ticket {
            title: "title".to_string(),
            description: description.to_string(),
            status: status.to_string(),
        };
        let ticket2 = Ticket {
            title: "title2".to_string(),
            description: description.to_string(),
            status: status.to_string(),
        };
        assert_ne!(ticket1, ticket2);
    }

    #[test]
    fn test_status_not_matching() {
        let title = "title";
        let description = "description";
        let ticket1 = Ticket {
            title: title.to_string(),
            description: description.to_string(),
            status: "status".to_string(),
        };
        let ticket2 = Ticket {
            title: title.to_string(),
            description: description.to_string(),
            status: "status2".to_string(),
        };
        assert_ne!(ticket1, ticket2);
    }
}
