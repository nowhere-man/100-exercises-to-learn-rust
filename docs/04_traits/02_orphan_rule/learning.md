# 孤儿规则：扩展外部类型与实现冲突

[对应源码](../../../exercises/04_traits/02_orphan_rule/src/lib.rs)

## 固有方法与扩展 trait

`impl Type { ... }` 定义类型的固有方法，**不能在当前 crate 中为外部类型添加固有方法**。Crate 是 Rust 的编译单元；标准库的 `u32` 不属于当前 crate，因此不能直接写 `impl u32` 添加 `is_even`。

可以在自己的 crate 中定义 `IsEven`，再写 `impl IsEven for u32`。这类主要用于给外部类型添加方法的 trait 称为扩展 trait；调用时将它引入作用域即可。

## 孤儿规则与不重叠规则

对当前练习这种不涉及复杂泛型的实现，孤儿规则可以记为：**trait 或实现者类型，至少一方由当前 crate 定义**。

| Trait 来源 | 类型来源 | 是否符合此处的孤儿规则 |
| --- | --- | --- |
| 当前 crate | 当前 crate 或外部 crate | 是 |
| 外部 crate | 当前 crate | 是 |
| 外部 crate | 外部 crate | 否 |

这条规则避免两个独立的下游 crate 都为同一个外部类型实现同一个外部 trait，导致依赖它们的程序出现实现冲突。它限制实现的归属，使组合依赖时行为可确定。

还要单独检查**实现是否重叠**：即使有资格实现，也不能为同一种情况提供两份冲突的实现。复杂泛型还有更细的规则，不能把上表当作所有泛型实现的完整判定方法。

## 同名 trait 不等于同一个 trait

源码里的 `trait PartialEq` 是当前 crate 自己定义的 trait，与 `std::cmp::PartialEq` 不同。因此 `impl PartialEq for u32` 满足此处的孤儿规则。

若明确写成 `impl std::cmp::PartialEq for u32`，trait 和类型都来自标准库，便违反孤儿规则，也不能借此覆盖标准库已有的实现。**判断 trait 身份要看它的定义和路径，不能只看名称。**
