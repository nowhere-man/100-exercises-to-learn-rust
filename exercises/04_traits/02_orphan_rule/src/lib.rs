// 学习笔记：docs/04_traits/02_orphan_rule/learning.md
// 测试命令： cargo test --manifest-path exercises/04_traits/02_orphan_rule/Cargo.toml



/*
当一个类型是在另一个crate中定义的（例如，来自Rust标准库的u32），你不能直接为它定义新的方法。
impl u32 {
    fn is_even(&self) -> bool {
        self % 2 == 0
    }
}
编译器会报错：error[E0390]: cannot define inherent `impl` for primitive types

扩展特性是一种主要目的是向外部类型（如u32）附加新方法的特性。
通过定义IsEven特性然后为i32和u32实现它。只要IsEven在作用域内，你就可以自由地在这些类型上调用is_even方法。
// 引入特性
use my_library::IsEven;

fn main() {
    // 在实现了它的类型上调用其方法
    if 4.is_even() {
        // [...]
    }
}

在你能编写的特性实现中存在一些限制。最简单且最直接的一个是：你不能在一个crate中，为同一个类型两次实现同一个特性。

孤儿规则
当涉及多个crate时，情况变得更加微妙。特别地，以下至少有一项必须为真：
- 特性在当前crate中定义
- 实现者类型在当前crate中定义
这被称为Rust的孤儿规则。其目的是使方法解析过程无歧义。

想象以下情形：
- Crate A 定义了IsEven特性
- Crate B 为u32实现了IsEven
- Crate C 提供了IsEven特性针对u32的不同实现
- Crate D 同时依赖于B和C，并调用1.is_even()
应该使用哪个实现？是B中定义的吗？还是C中定义的？没有明确的答案，因此定义了孤儿规则以防止这种情况发生。得益于孤儿规则，无论是crate B还是crate C都不会编译成功。


可以理解成：你要给一个类型实现 trait，至少要有一方（trait或类型）是当前 crate 自己定义的。
先问两个问题：
1. 这个 trait 是不是当前 crate 定义的？
2. 这个类型是不是当前 crate 定义的？
对于你现在接触的简单实现，至少一个回答是“是”，才符合孤儿规则。

还要区分两个规则：
- 孤儿规则：你有没有资格写这个实现？
- 实现不能重叠：即使有资格，也不能为同一种情况提供两个相互冲突的实现。
*/

// TODO: this is an example of an orphan rule violation.
//  We're implementing a foreign trait (`PartialEq`, from `std`) on
//  a foreign type (`u32`, from `std`).
//  Look at the compiler error to get familiar with what it looks like.
//  Then delete the code below and move on to the next exercise.
trait PartialEq {
    fn eq(&self, _other: &Self) -> bool;
}
/*
这是当前 crate 自己定义的 PartialEq，与标准库的 std::cmp::PartialEq 是两个不同的 trait。
如果明确使用标准库的 trait：
impl std::cmp::PartialEq for u32 {
    fn eq(&self, other: &Self) -> bool {
        // ...
    }
}
就不允许了：trait 和类型都来自外部 crate，违反孤儿规则；也不能覆盖标准库已有的实现。
*/

impl PartialEq for u32 {
    fn eq(&self, _other: &Self) -> bool {
        todo!()
    }
}
