// 学习笔记：docs/04_traits/11_clone/learning.md
// 测试命令： cargo test --manifest-path exercises/04_traits/11_clone/Cargo.toml

/*
Clone是Rust标准库中定义的一个特性：
pub trait Clone {
    fn clone(&self) -> Self;}

它的方法clone接受一个引用self并返回一个相同类型的新拥有实例。

我们可以在调用clone创建一个新的String实例后再调用consumer：

fn consumer(s: String) { /* ... */ }

fn example() {
    let mut s = String::from("hello");
    let t = s.clone();
    consumer(t);
    s.push_str("!"); // 正常}}
我们不是将s的所有权交给consumer，而是通过s克隆创建一个新的String(通过s.clone)并将其给consumer。这样s在调用consumer之后依然有效并可使用。

把clone想象成深拷贝对象的一种方式。

要让一个类型Clone，我们必须为其实现Clone特性。通常通过派生成功现Clone：
#[derive(Clone)]
struct MyType {
    // 字段落}
编译器为你的MyType实现了Clone，如同所期望：克隆了MyType的逐个字段并构造新MyType。
记住可以用cargo expand或IDE探索由derive宏生成的代码。

*/

// TODO: add the necessary `Clone` implementations (and invocations)
//  to get the code to compile.
// Clone 是允许显式复制，Copy 才会让赋值和按值传参隐式复制。
pub fn summary(ticket: Ticket) -> (Ticket, Summary) {
    (ticket.clone(), ticket.summary()) // 元组表达式从左到右计算
}

#[derive(Clone)]
pub struct Ticket {
    pub title: String,
    pub description: String,
    pub status: String,
}

impl Ticket {
    pub fn summary(self) -> Summary {
        Summary {
            title: self.title,
            status: self.status,
        }
    }
}

pub struct Summary {
    pub title: String,
    pub status: String,
}
