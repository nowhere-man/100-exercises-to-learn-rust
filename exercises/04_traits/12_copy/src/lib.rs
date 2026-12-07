// 学习笔记：docs/04_traits/12_copy/learning.md
// 测试命令： cargo test --manifest-path exercises/04_traits/12_copy/Cargo.toml


/*
Copy是Rust标准库中定义的另一个特性
pub trait Copy: Clone { }  // Copy: Clone 只表示：实现 Copy 的类型，也必须实现 Clone，不是说 Copy 内部调用 Clone。

它是一个标记特性，类似于Sized。

如果一个类型实现了Copy，创建该类型的实例时就不需要显式调用.clone()：Rust会隐式地为你处理。


fn consumer(s: u32) { /* ... */ }fn example() {
    let s: u32 = 5;
    consumer(s);
    let t = s + 1; // 无错误！}}
u32就是一个实现Copy的类型示例，因此上述代码能无误编译：当调用consumer(s)时，Rust通过对s进行位级复制来创建一个新的u32实例，然后将这个新实例传递给consumer。这一切都在幕后自动完成，无需你的介入。


Copy并不等同于“自动克隆”，尽管它暗示了这一点。类型必须满足一些条件才能被允许实现Copy。

首先，它必须实现Clone，因为Copy是Clone的子特性。

如果Rust能够_隐式_创建类型的实例，那么通过调用.clone()也应该能够_显式_创建新实例。

但这还不是全部。还需满足几个其他条件：
1. 类型不管理任何额外资源（如堆内存、文件句柄等），除了它在内存中占用的std::mem::size_of字节。
2. 类型不是可变引用（&mut T）。

如果这两个条件都满足，那么Rust就可以通过执行原实例的位级复制安全地创建一个新实例——这常被称为memcpy操作，源自C标准库中执行位级复制的函数。
1. Rust 这样设计，是为了让隐式复制具有固定、简单的语义；需要执行自定义复制逻辑时，调用者明确写 .clone()。这与 C++ 赋值或初始化时可以调用自定义拷贝操作的设计不同。
2. 当我们介绍所有权和可变借用时，明确了一条规则：任何时候对一个值只能有一个可变借用。 这就是&mut u32不实现Copy的原因，即便u32本身实现了。
如果&mut u32实现了Copy，你就可以创建多个指向同一值的可变引用，并同时在多处修改它。 这将违反Rust的借用规则！因此，无论T是什么，&mut T都不实现Copy。

大多数情况下，你不需要手动实现Copy。 你可以这样派生它：
#[derive(Copy, Clone)]
struct MyStruct {
    field: u32,
}

实现 Copy  → 必须先实现 Clone
实现 Clone → 不一定有资格实现 Copy
Clone 表示“有一个显式创建副本的方法”；Copy 额外表示“直接复制这些位也安全”。 后一个条件比前一个严格得多。
 */

use std::ops::Add;

// TODO: implement the necessary traits to make the test compile and pass.
//  You *can't* modify the test.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WrappingU32 {
    value: u32,
}

impl Add for WrappingU32 {
    type Output=WrappingU32;

    fn add(self, rhs: Self) -> Self::Output {
        Self { value: self.value.wrapping_add(rhs.value) }
    }
}

impl WrappingU32 {
    pub fn new(value: u32) -> Self {
        Self { value }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ops() {
        let x = WrappingU32::new(42);
        let y = WrappingU32::new(31);
        let z = WrappingU32::new(u32::MAX);
        assert_eq!(x + y + y + z, WrappingU32::new(103));
    }
}
