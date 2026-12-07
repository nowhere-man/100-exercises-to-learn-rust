# 运算符重载：比较 trait 与默认方法

[对应源码](../../../exercises/04_traits/03_operator_overloading/src/lib.rs)

## 运算符对应的 trait

Rust 通过实现指定的 trait 为自定义类型定义运算符行为。

| 运算符 | Trait | 标准库模块 |
| --- | --- | --- |
| `+`、`-`、`*`、`/`、`%` | `Add`、`Sub`、`Mul`、`Div`、`Rem` | `std::ops` |
| `==`、`!=` | `PartialEq` | `std::cmp` |
| `<`、`>`、`<=`、`>=` | `PartialOrd` | `std::cmp` |

与 C++ 的 `operator==` 等重载相比，Rust 把可重载的行为组织为标准 trait：同一能力也能用作泛型约束，调用者可以明确要求类型支持它。

## `PartialEq` 与左右操作数

下面省略了与本例无关的约束：

```rust
trait PartialEq<Rhs = Self> {
    fn eq(&self, other: &Rhs) -> bool;

    fn ne(&self, other: &Rhs) -> bool {
        !self.eq(other)
    }
}
```

`Self` 是实现 trait 的类型，即左操作数类型；`Rhs` 是右操作数类型。`Rhs = Self` 表示默认两边同类型，因此 `impl PartialEq for Ticket` 等价于 `impl PartialEq<Ticket> for Ticket`。

`x == y` 可理解为 `PartialEq::eq(&x, &y)`，比较会借用两边，**不会因为比较而移动 `String` 等值**。这里不能照抄成 `x.eq(y)`：方法的右参数需要引用。

跨类型比较需要对应的实现，例如：

```rust
struct UserId(u32);

impl PartialEq<u32> for UserId {
    fn eq(&self, other: &u32) -> bool {
        self.0 == *other
    }
}
```

这直接比较 `UserId` 和 `u32`，没有先把 `UserId` 隐式转换为 `u32`。该实现只支持这个方向；反向比较需另有实现。

## 默认方法与值比较

Trait 可以给方法提供默认方法体；实现者可以省略该方法，也可以覆盖。本例只需实现逐字段比较的 `eq`，便能使用默认 `ne`。

**`ne` 必须与 `eq` 一致：`a != b` 等价于 `!(a == b)`。** 源码里的 `!eq(self, other)` 调用的是导入的 `std::ptr::eq`，对于这里的 `&Ticket` 比较对象地址，而不是字段内容。两个地址不同但字段相同的 `Ticket` 会因此同时满足 `==` 和 `!=`。正确的否定应为 `!self.eq(other)`，通常直接保留默认 `ne` 更简单。
