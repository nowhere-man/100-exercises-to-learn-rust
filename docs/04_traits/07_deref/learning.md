# Deref：借用转换与方法调用

[对应源码](../../../exercises/04_traits/07_deref/src/lib.rs)

## 解引用目标与引用转换

`Deref` 让一个类型能通过共享引用访问其目标数据；下面省略了与本例无关的约束：

```rust
trait Deref {
    type Target;
    fn deref(&self) -> &Self::Target;
}
```

`Target` 是关联类型：在具体实现里指定解引用目标。`Self::Target` 是这个目标类型；`&Self::Target` 即 `&(Self::Target)`，表示目标数据的共享引用。`::` 访问关联类型，区别于访问对象字段的 `.`。

`String` 实现 `Deref<Target = str>`。当返回值、函数实参或变量类型等位置需要 `&str` 时，编译器可以将 `&String` 转为 `&str`；这称为解引用强制转换（deref coercion）。例如：

```rust
fn text(s: &String) -> &str {
    s
}
```

**转换有方向，且转换的是引用：`&String → &str`。** 它不会复制文本、移动 `String`，也不负责把 `&str` 变成拥有所有权的 `String`。两个类型不能因此任意互换。

## 自动借用与自动解引用

点号调用时，Rust 会根据方法接收者的要求自动借用，并在查找方法时尝试自动解引用。

`ticket.status()` 对于 `fn status(&self)` 可理解为 `Ticket::status(&ticket)`；不必因为接收者写成值就手动添加 `&`。**是否按值传递由 `self` 参数决定，不由点号左边的写法决定。**

`self.title.trim()` 中，`title` 是 `String`，而 `trim` 是 `str` 的方法；方法查找通过 `Deref` 找到它，并按 `&self` 的要求借用文本。自动借用与引用强制转换是相关但不同的机制。

若两层类型存在同名方法，Rust 按接收者候选顺序查找，并非任选一个。需要明确某个实现时可使用 `Type::method(...)` 或 `<Type as Trait>::method(...)` 的显式调用形式。

## `trim` 返回视图

`trim()` 去掉首尾空白后返回 `&str`，仍借用原来的文本。访问器中的 `self.title.trim()` **不会修改保存的 `String`，也不会分配新字符串**；只是返回范围更小的文本视图。
