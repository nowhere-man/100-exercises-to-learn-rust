// 学习笔记：docs/04_traits/05_trait_bounds/learning.md
// 测试命令： cargo test --manifest-path exercises/04_traits/05_trait_bounds/Cargo.toml
// TODO: Add the necessary trait bounds to `min` so that it compiles successfully.
//   Refer to the documentation of the `std::cmp` module for more information on the traits you might need.
//
// Note: there are different trait bounds that'll make the compiler happy, but they come with
// different _semantics_. We'll cover those differences later in the course when we talk about ordered
// collections (e.g. BTreeMap).


/*
<T> 表示函数接受某种类型 T，但不是所有类型都能使用 <=。编译器不能假设 T 一定支持比较。
==、`!=` 对应 PartialEq。
- <、`<=`、`>`、`>=` 对应 PartialOrd。
T: PartialOrd 读作：类型 T 必须实现 PartialOrd。这就是 trait bound，即 trait 约束。
它有两个作用：
- 函数内部：编译器允许你对 T 使用 <=。
- 调用函数时：传入类型如果没有实现 PartialOrd，就会被拒绝。

也可以用等价的 where 写法


---

derive 给类型生成实现 // #[derive(...)] 只能用于结构体、枚举和联合体，不能放在函数上。
trait 约束给泛型参数提出要求。


*/
/// Return the minimum of two values.
pub fn min<T: PartialOrd>(left: T, right: T) -> T {
    if left <= right {
        left
    } else {
        right
    }
}

pub fn max<T>(left: T, right: T) -> T
where
    T:  PartialOrd
{
    if left >= right {
        left
    } else {
        right
    }
}