# Trait：定义接口与调用方法

[对应源码](../../../exercises/04_traits/01_trait/src/lib.rs)

## 定义与实现

Trait（特征，也常译为特性）用一组方法描述类型应提供的能力；`impl Trait for Type` 为具体类型提供实现。

```rust
trait IsEven {
    fn is_even(self) -> bool;
}

impl IsEven for u32 {
    fn is_even(self) -> bool {
        self % 2 == 0
    }
}
```

`trait IsEven` 声明接口；没有方法体的声明以 `;` 结尾。`impl IsEven for u32` 表示让 `u32` 实现这个接口，同一 trait 也可以为 `i32` 提供另一份实现。

可以类比 Go 的 interface，但 **Rust 通常需要显式写出 trait 实现**；仅仅拥有同名方法不会自动满足 trait。

## 方法接收者与调用条件

`Self` 表示实现 trait 的类型，`self` 表示调用方法的当前值。方法签名决定接收方式：`self` 按值接收，`&self` 共享借用，`&mut self` 可变借用。

本例的 `is_even(self)` 按值接收；`u32` 和 `i32` 支持隐式复制，所以调用后仍可使用原变量。对不支持隐式复制的类型，按值调用通常会移动所有权。

通过 `42u32.is_even()` 这样的点号语法调用 trait 方法，通常需要：

- 接收者类型实现该 trait。
- trait 在当前作用域内，可通过 `use crate::IsEven;` 引入。

如果 trait 就定义在调用所在的模块，或属于 prelude（每个模块自动引入的一组常用类型和 trait），便无需额外 `use`。本例测试中的 `use super::*;` 已引入父模块的 `IsEven`。
