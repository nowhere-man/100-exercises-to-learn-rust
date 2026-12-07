// 学习笔记：docs/04_traits/08_sized/learning.md
// 测试命令： cargo test --manifest-path exercises/04_traits/08_sized/Cargo.toml


/*
将 &str 表示为堆栈上的单一 usize（一个指针）似乎是合理的。然而事实并非如此。&str 在指针旁边存储了一些元数据：它所指向切片的长度。


str 是一个动态大小类型（Dynamically Sized Type, DST）。
DST是一种其大小在编译时未知的类型。
每当你拥有一个指向DST的引用，比如&str时，它必须包含额外的关于所指数据的信息。
它是一个胖指针。对于&str而言，它存储了所指向切片的长度。


Rust的标准库定义了一个叫做 Sized 的特性。
pub trait Sized {
    // 这是一个空特性，无需实现任何方法。}
如果一个类型的大小在编译时已知，则它是 Sized 的。换句话说，它不是DST。

Sized 是一个标记特质。标记特质不需要实现任何方法。它不定义任何行为。它仅用于标记类型具有某些属性。 这个标记随后被编译器利用，以启用特定行为或优化。
特别地，Sized 也是一个自动特质。你不需要显式实现它；编译器会根据类型的定义自动为你实现。

迄今为止我们见过的所有类型都是 Sized 的：u32、String、bool 等。
str 不是 Sized 的。然而，&str 是 Sized！我们在编译时知道它的大小：两个 usize，一个用于指针，一个用于长度。

*/
pub fn example() {
    // Trying to get the size of a str (or any other DST)
    // via `std::mem::size_of` will result in a compile-time error.
    //
    // TODO: Comment out the following line and move on to the next exercise.
    // std::mem::size_of::<str>();
}
