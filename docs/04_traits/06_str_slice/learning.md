# 字符串切片：所有权、视图与访问器

[对应源码](../../../exercises/04_traits/06_str_slice/src/lib.rs)

## `String`、`str` 与 `&str`

`String` 拥有可增长的 UTF-8 文本；`str` 表示 UTF-8 文本切片，通常通过引用 `&str` 使用。

| 类型 | 借用或拥有的对象 | 便于理解的内存组成 |
| --- | --- | --- |
| `String` | 拥有堆上的文本缓冲区 | 数据指针、字节长度、容量 |
| `&String` | 借用一个 `String` 对象 | 指向该对象的引用 |
| `&str` | 借用一段 UTF-8 文本 | 数据指针、字节长度 |

表中描述组成，不保证 `String` 各字段在内存中的具体顺序。字符串字面量 `"hello"` 提供 `&'static str`，其文本不由某个 `String` 管理。

## 切片只借用数据

```rust
let mut s = String::with_capacity(5);
s.push_str("hello");
let slice: &str = &s[1..]; // "ello"
```

`s` 的数据指针指向缓冲区开头的 `h`，`slice` 的数据指针指向 `e`，长度为 4 字节。切片不会复制文本，也不拥有缓冲区；丢弃切片不会释放 `s` 的堆内存。

`&str` 不负责管理或扩容，所以无需保存容量。**长度和切片索引按字节计算，边界必须位于 UTF-8 字符边界**；此例全是 ASCII，索引 1 合法。

这可以类比 C++ 的 `std::string_view`，但 Rust 会检查借用关系：引用有效期间，拥有者必须有效；借用仍被使用时，也不能任意修改字符串。

## 访问文本优先使用 `&str`

`&String` 要求引用指向一个现存的 `String` 对象；`&str` 只要求有一段有效文本，来源可以是整个 `String`、其中一部分或字面量。因此只需读文本的接口通常优先使用 `&str`。

本例访问器可写 `self.title.as_str()` 显式借用文本，也可在返回类型为 `&str` 时写 `&self.title`。后一种依靠 `String` 的解引用强制转换，详见 [Deref 笔记](../07_deref/learning.md)。返回的引用借自当前 `Ticket`，不会创建新字符串。
