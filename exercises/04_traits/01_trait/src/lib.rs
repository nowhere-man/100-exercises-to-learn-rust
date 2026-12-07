// 学习笔记：docs/04_traits/01_trait/learning.md
// 测试命令： cargo test --manifest-path exercises/04_traits/01_trait/Cargo.toml


/*
特性是Rust定义接口的方式。
特性定义了一组类型必须实现的方法，以满足特性的契约。
特性定义的语法如下：

trait <TraitName> {
    fn <method_name>(<parameters>) -> <return_type>;
}

为类型实现特性时，我们使用 impl 关键字，就像我们为常规方法那样，但语法略有不同：
impl <TraitName> for <TypeName> {
    fn <method_name>(<parameters>) -> <return_type> {
        // Method body
    }
}

调用特性方法时，我们使用.操作符，就像调用常规方法一样

要调用特性方法，两件事必须为真：
- 类型必须实现了该特性。
- 特性必须在作用域内。

为满足后者，你可能需要添加一个 use 语句来引入特性：use crate::MaybeZero;
如果：
- 特性在调用发生的同一模块中定义。
- 特性定义在标准库的预置中。(预置是一组自动导入到每个Rust程序中的特性和类型。这就像是在每个Rust模块开头添加了 use std::prelude::*;。)

*/


// Define a trait named `IsEven` that has a method `is_even` that returns a `true` if `self` is
// even, otherwise `false`.
//
// Then implement the trait for `u32` and `i32`.

trait IsEven {
    fn is_even(self) -> bool;
}

impl IsEven for u32 {
    fn is_even(self) -> bool {
        self % 2 == 0
    }
}

impl IsEven for i32 {
    fn is_even(self) -> bool {
        self % 2 == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_u32_is_even() {
        assert!(42u32.is_even());
        assert!(!43u32.is_even());
    }

    #[test]
    fn test_i32_is_even() {
        assert!(42i32.is_even());
        assert!(!43i32.is_even());
        assert!(0i32.is_even());
        assert!(!(-1i32).is_even());
    }
}
