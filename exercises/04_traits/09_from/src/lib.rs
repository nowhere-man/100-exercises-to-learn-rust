// 学习笔记：docs/04_traits/09_from/learning.md
// 测试命令： cargo test --manifest-path exercises/04_traits/09_from/Cargo.toml


/*
impl Ticket {
    pub fn new(title: String, description: String, status: String) -> Self {
        // [...]
    }
}
let ticket = Ticket::new("A title".into(), "A description".into(), "To-Do".into());

"A title"是类型&str。这里类型不匹配：期望一个String，但我们有一个&str。这次没有魔法会拯救我们，我们需要进行转换。

备注：Deref 提供的转换有方向，而且转换的是引用，不是自动创建拥有所有权的值。
String 实现 Deref<Target = str>，允许的是：&String → &str
而上面需要的是：&str → String
这是反方向，还需要创建一个拥有文本的 String，不属于 Deref 的作用。
这里 .into() 是你显式调用了转换方法；编译器根据参数需要 String，推导转换的目标类型。对这段非空文本，转换会分配堆缓冲区并复制文本。
Deref 不是“两个类型可以任意互转”，而是允许通过一个类型借用它所指向的数据。


Rust标准库为**可转换**定义了两个特性：From和Into，位于std::convert`模块中。
trait From<Source>: Sized {
    fn from(value: Source) -> Self;
}

trait Into<Target>: Sized {
    fn into(self) -> Target;
}
重点：From是给target调用的，Into是给source调用的。

这些定义展示了我们之前未见过的几个概念：Supertrait、泛型和隐式约束。我们先来拆解这些。
Supertrait / Subtrait： From: Sized语法意味着From是一个SubtraitSized：任何实现了From的类型也必须实现Sized。或者可以说Sized是From的Supertrait。
泛型：From和Into都是泛型特性。它们带有一个参数T，代表转换的类型。T是一个占位符，实际类型，将在实现或使用特性时指定。
隐式约束：每次有泛型参数时，编译器都默认它实现了Sized。
例如：

pub struct Foo<T> {
    inner: T,
}

实际上等同于：

pub struct Foo<T>
where
    T: Sized,  // 这被称为约束  它指定此实现仅适用类型T`实现`Sized`  你可以要求多个特性被实现 使用+符号 如Sized + PartialEq<T>
{
    inner: T,
}

在std的文档中，你可以看到哪些类型实现了From特性。你会发现&str实现了From<&str> for String。因此，我们可以写：
let title = String::from("A title");

From和Into是对称特性。特别是，任何实现了From的类型都会自动实现一个空白实现Into：
impl<T, U> Into<U> for T
where
    U: From<T>,
{
    fn into(self) -> U {
        U::from(self)
    }
}
如果类型T实现了From<U>，那么Into<T> for U会自动实现。这就是我们能写let title = "A title".into();的原因。



每次看到.into()，你都在见证了一次类型间的转换。目标类型是什么？
大多数情况下，目标类型是：函数/方法签名指定（如上例Ticket::new）- 变量声明时类型注解（例let title: String = "A title".into()）。
只要编译器能无歧义地从上下文中推断目标类型，.into()就会工作。


-----
`from` 和 into 都是在显式调用类型转换，但它们本质上是普通的 trait 函数，不是类似 as 的特殊转换语法。 转换具体做什么，由对应的实现决定。


想把 u32 转换成 WrappingU32，就给目标类型实现 From<来源类型>：
impl From<u32> for WrappingU32 {
    fn from(value: u32) -> Self {
        Self { value }
    }
}
读成一句话就是：为 WrappingU32 定义“如何从一个 u32 创建自己”。
于是你可以这样调用：
let a = WrappingU32::from(42u32);
let b: WrappingU32 = 42u32.into();
这两句使用同一套转换逻辑：前者从目标类型出发，后者从来源值出发。标准库提供了通用实现，所以实现 From<u32> for WrappingU32 后，会自动获得 Into<WrappingU32> for u32，不需要再手写 Into。
 into() 不会自己推测或重新生成转换逻辑，它直接调用你实现的 from()。

标准库提供了这样的通用实现：
 impl<T, U> Into<U> for T
 where
     U: From<T>,
 {
     fn into(self) -> U {
         U::from(self)
     }
 }

.into() 没写目标类型，是因为可以从上下文推导：
let b: WrappingU32 = 42u32.into();
//     ↑ 这里告诉编译器转换目标
自动获得转换实现，不等于调用时会自动转换。 比如函数要求 WrappingU32，你仍需要显式写 .into() 或 WrappingU32::from(...)
还有一个边界：From / Into 约定用于不会因输入值而失败、语义上不丢失信息的转换；
如果可能失败，比如把任意 u32 转成 u8，应该考虑 TryFrom / TryInto。这也是它们与可能截断数值的 as 转换的重要区别。


----
let a = WrappingU32::from(42u32);
let b: WrappingU32 = 42u32.into();
这两句的转换方向完全一样：u32 → WrappingU32,只是表达角度不同
let a = String::from("hello");   // 目标类型：从这个值创建我
let b: String = "hello".into();  // 来源值：把我转换成目标类型

*/


// TODO: Implement the `From` trait for the `WrappingU32` type to make `example` compile.

pub struct WrappingU32 {
    value: u32,
}

impl From<u32> for WrappingU32 {
    fn from(value: u32) -> Self {
        Self {
            value
        }
    }
}

fn example() {
    let wrapping: WrappingU32 = 42.into();
    let wrapping = WrappingU32::from(42);
}
