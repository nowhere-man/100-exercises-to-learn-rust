# Clone：显式复制与所有权保留

[对应源码](../../../exercises/04_traits/11_clone/src/lib.rs)

## 借用原值，创建新值

`Clone` 的核心方法是 `fn clone(&self) -> Self`：共享借用原值，返回同类型的新值。

```rust
fn consumer(s: String) {}

let mut s = String::from("hello");
consumer(s.clone());
s.push_str("!");
```

`consumer` 拿走的是克隆结果的所有权，原来的 `s` 仍可使用。`String::clone` 复制文本，结果独立拥有缓冲区；**`Clone` 一般不保证深拷贝**，例如共享引用的克隆结果仍指向原数据，具体语义由实现决定。

`#[derive(Clone)]` 会对各字段分别调用 `clone`，前提是字段满足所需的 `Clone` 约束。它不会绕过字段自身的复制语义。

## `Clone` 不改变移动规则

只有 `Clone` 不会让赋值、按值传参自动复制；调用者仍需显式写 `.clone()`。让这些操作隐式复制的是 `Copy`，详见 [Copy 笔记](../12_copy/learning.md)。

与 C++ 的拷贝构造可由初始化或传参隐式触发相比，Rust 让可能有成本的复制显式出现；本例克隆三个 `String` 会复制其文本。

## 元组表达式的求值顺序

源码的 `(ticket.clone(), ticket.summary())` 从左到右计算：先借用 `ticket` 创建完整副本，再调用按值接收的 `summary(self)`，消耗原来的 `ticket`。

`summary` 将原 `title`、`status` 移入 `Summary`，未返回的 `description` 被清理；元组中的 `Ticket` 是先前创建的副本。**若先调用 `ticket.summary()`，就不能再对已移动的 `ticket` 调用 `clone()`。**
