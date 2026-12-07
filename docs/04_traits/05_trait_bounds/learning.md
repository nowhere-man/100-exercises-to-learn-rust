# Trait 约束：泛型函数需要哪些能力

[对应源码](../../../exercises/04_traits/05_trait_bounds/src/lib.rs)

## 泛型参数与能力要求

`<T>` 声明一个类型参数，表示函数适用于某种类型 `T`；编译器不会假设所有类型都支持比较。

```rust
pub fn min<T: PartialOrd>(left: T, right: T) -> T {
    if left <= right { left } else { right }
}
```

`T: PartialOrd` 称为 trait bound（trait 约束），读作“`T` 必须实现 `PartialOrd`”。它让函数内部可以使用 `<=`，也让调用处拒绝不满足约束的类型。`==`、`!=` 需要 `PartialEq`；大小关系需要 `PartialOrd`。

两个参数和返回值都使用同一个 `T`，所以本例要求它们类型相同。函数按值接收，最后返回选中的值；`PartialOrd` 本身并不意味着类型支持隐式复制。

## `where` 与多个约束

`fn min<T>(...) -> T where T: PartialOrd` 与上面的约束写法等价。`where` 将要求集中放在签名末尾，约束多时更容易阅读；多个 trait 要求可写成 `T: TraitA + TraitB`。

**派生为类型提供实现，约束为泛型提出要求。** `#[derive(PartialOrd)]` 不用于函数；`T: PartialOrd` 也不会替 `T` 生成比较实现。

## 部分比较的边界

`PartialOrd` 允许某些值无法比较，因此不保证任意两个值都有确定的先后关系。例如浮点数 `NaN` 与普通数比较时，`<=` 为 `false`；上面这个 `min` 会直接返回右值，不能据此认为右值一定更小。

约束既要让代码通过编译，也要符合需要的语义；当前源码使用的是部分比较。
