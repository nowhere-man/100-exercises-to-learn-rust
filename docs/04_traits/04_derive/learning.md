# Derive：自动生成实现与调试输出

[对应源码](../../../exercises/04_traits/04_derive/src/lib.rs)

## 手写比较与完整解构

手写 `PartialEq` 时，新增字段容易漏掉比较。解构（用模式拆出字段）可以让编译器帮助检查字段是否齐全：

```rust
let Ticket { title, description, status } = self;
let Ticket {
    title: other_title,
    description: other_description,
    status: other_status,
} = other;
```

这里 `self` 和 `other` 都是 `&Ticket`，拆出的字段是引用，不会移动原来的字符串。`title: other_title` 表示将 `title` 字段绑定到另一个变量名，避免遮蔽。模式没有写 `..`，所以新增字段会让这两处解构报错；这能提醒更新实现，但仍需自己写比较逻辑。

## 派生宏

宏是编译期间的代码生成机制；`#[derive(...)]` 是放在类型定义上的属性，用于自动生成 trait 实现。

```rust
#[derive(PartialEq, Debug)]
struct Ticket {
    title: String,
    description: String,
    status: String,
}
```

派生 `PartialEq` 会逐字段比较，新增字段会自动参与比较；前提是各字段支持相应的比较。派生 `Debug` 会生成适合调试的表示。**`derive` 生成的是普通 trait 实现；需要自定义语义时仍可手写实现。** 同一 trait 不能既派生又重复手写。

`#[derive(...)]` 可用于结构体、枚举和联合体，具体宏是否支持某类类型另有要求；不能把它放在函数上代替泛型约束。查看生成代码可使用已安装的 `cargo expand` 或 IDE 的宏展开功能。

## 为什么断言需要 `Debug`

`assert_eq!` 和 `assert_ne!` 除了比较，还会在断言失败时输出两边的值，所以本例的 `Ticket` 同时需要 `PartialEq` 和 `Debug`。即使某次断言实际会成功，编译时仍要满足这些要求。

普通的 `assert!(a == b)` 只断言布尔结果，不需要为 `a`、`b` 提供调试表示。源码的手写 `Debug::fmt` 使用 `debug_struct`、`field` 和 `finish` 组织结构体调试输出；对于这里的常规字段，派生即可实现这一用途。
