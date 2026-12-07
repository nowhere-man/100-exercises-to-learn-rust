# From 与 Into：显式转换与目标类型推导

[对应源码](../../../exercises/04_traits/09_from/src/lib.rs)

## 同一方向，两种调用方式

`From` 和 `Into` 是 `std::convert` 中描述值转换的 trait；`from`、`into` 是普通 trait 函数，转换动作由实现决定。

```rust
trait From<T>: Sized {
    fn from(value: T) -> Self;
}

trait Into<T>: Sized {
    fn into(self) -> T;
}
```

`From<T>` 的 `T` 是来源类型，`Self` 是目标类型；`Into<T>` 的 `Self` 是来源类型，`T` 是目标类型。

```rust
let a = String::from("hello");
let b: String = "hello".into();
```

两句方向都是 **`&str → String`**，只是前者从目标类型表达，后者从来源值表达。这里创建拥有文本的字符串，对非空文本需要分配缓冲区并复制字节。其他转换是否分配或复制取决于各自实现，不能从 `.into()` 这个名字推断。

## 实现 `From` 自动获得 `Into`

本例为目标类型定义 `impl From<u32> for WrappingU32`，即“如何从 `u32` 创建一个 `WrappingU32`”。标准库已有以下通用实现（blanket implementation，适用于所有满足约束的类型）：

```rust
impl<T, U> Into<U> for T
where
    U: From<T>,
{
    fn into(self) -> U {
        U::from(self)
    }
}
```

所以 `WrappingU32::from(42u32)` 和 `let x: WrappingU32 = 42u32.into()` 使用同一套转换逻辑，无需再手写 `Into`。这不是两种类型的双向转换，也不是 `Into` 自己生成另一份转换逻辑。

## 显式调用与类型推导

`.into()` 的目标类型通常来自变量类型注解、函数参数类型或返回类型；上下文不足时，编译器无法知道该转成哪种类型。

**自动获得实现，不等于调用处自动转换。** 函数要求 `String` 时，传字面量仍需显式写 `.into()` 或 `String::from(...)`；`Deref` 只提供借用方向的 `&String → &str`，不能代替此处创建拥有者的转换。

与 C++ 的隐式转换构造函数不同，Rust 通常要求在值转换处明确调用，使转换和可能的资源开销可见。

`From`/`Into` 约定用于不会因输入值而失败、语义上不丢失信息的转换。任意 `u32 → u8` 可能超出范围，应使用可失败的 `TryFrom`/`TryInto`；`as` 则是另一类转换语法，数值转换可能截断。

## Supertrait 与默认 `Sized` 约束

`From<T>: Sized` 中的冒号要求实现 `From<T>` 的目标类型也满足 `Sized`；这里 `Sized` 是 supertrait（父 trait），表达能力要求，不是继承字段。

普通泛型类型参数也默认带有 `Sized` 约束，例如 `struct Foo<T> { inner: T }` 中的 `T` 默认要求大小固定；不适用时可用 `T: ?Sized` 放宽。`where T: Sized + PartialEq` 表示同时要求这些能力，而不是为类型生成实现。
