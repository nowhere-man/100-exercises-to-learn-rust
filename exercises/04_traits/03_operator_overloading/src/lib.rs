// 学习笔记：docs/04_traits/03_operator_overloading/learning.md
// 测试命令： cargo test --manifest-path exercises/04_traits/03_operator_overloading/Cargo.toml



/*
在Rust中，运算符是通过trait来实现的。对于每个运算符，都存在一个相应的trait来定义该运算符的行为。通过为你的类型实现这些trait，你就能解锁使用对应的运算符。

PartialEq特质定义了==和!=这两个运算符的行为
// 从Rust标准库中简化得来的`PartialEq`特质定义
pub trait PartialEq {
    // 必须实现的方法
    // `Self`是一个Rust关键字，表示“实现该特质的类型”
    fn eq(&self, other: &Self) -> bool;

    // 默认提供的方法
    fn ne(&self, other: &Self) -> bool { ... }
}
当你编写x == y时，编译器会查找x和y类型的PartialEq特质的实现，并将x == y替换为x.eq(y)。这是一种语法糖！
x和y类型不一定要同类型：（针对 x == y，使用的是左边类型为右边类型实现的 PartialEq。）
标准库的定义简化如下：
pub trait PartialEq<Rhs = Self> {
    fn eq(&self, other: &Rhs) -> bool;
}
Self：实现 trait 的类型，也就是左操作数的类型。
Rhs：右操作数的类型，名字来自 right-hand side。
Rhs = Self：默认右边与左边同类型，但可以指定不同类型。

可以显式定义跨类型比较：
impl PartialEq for Ticket { /* ... */ }  // 相当于impl PartialEq<Ticket> for Ticket { /* ... */ }
struct UserId(u32);

impl PartialEq<u32> for UserId {
    fn eq(&self, other: &u32) -> bool {
        self.0 == *other
    }
}
这里没有把 UserId 隐式转换成 u32，而是直接调用接收这两种不同类型的比较实现。


运算符	Trait
+	            Add
-	            Sub
*	            Mul
/	            Div
%	            Rem
== 和 !=	    PartialEq
<、>、<=、>=	PartialOrd
算术运算符位于std::ops模块中，而比较运算符则位于std::cmp模块。

关于PartialEq::ne的注释说明它是“提供的方法”。这意味着PartialEq在其特质定义中为ne提供了一个默认实现
即定义片段中的省略号{ ... }所代表的部分。如果展开这部分，它看起来是这样的：
pub trait PartialEq {
    fn eq(&self, other: &Self) -> bool;

    fn ne(&self, other: &Self) -> bool {
        !self.eq(other)
    }
}
ne是eq的否定。由于提供了默认实现，当你为自己的类型实现PartialEq时，可以省略实现ne。实现eq就足够了
然而，你并不一定要使用默认实现。在实现特质时，你可以选择覆盖它




*/
use std::{cmp::PartialEq, ptr::eq};

struct Ticket {
    title: String,
    description: String,
    status: String,
}

// TODO: Implement the `PartialEq` trait for `Ticket`.

impl PartialEq for Ticket {
    // Self 表示类型，`self` 表示当前调用这个方法的值。
    fn eq(&self, other: &Self) -> bool {
        self.title == other.title && self.description == other.description && self.status == other.status
    }

    fn ne(&self, other: &Self) -> bool {
        !eq(self, other)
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
        assert!(ticket1 == ticket2);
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
        assert!(ticket1 != ticket2);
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
        assert!(ticket1 != ticket2);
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
        assert!(ticket1 != ticket2);
    }
}
