// 学习笔记：docs/06_ticket_management/06_lifetimes/learning.md
// 测试命令： cargo test --manifest-path exercises/06_ticket_management/06_lifetimes/Cargo.toml
/*

Vec::iter() 返回了一个 std::slice::Iter。
Iter 的定义是：pub struct Iter<'a, T> { ... }  其中'a 是一个 生命周期参数。

生命周期是 Rust 编译器用来追踪引用（无论是可变还是不可变）有效时间的 标签。
引用的生命周期受到它所指向值的作用域限制。

Rust 总是在编译时确保：引用不会在其指向的值被丢弃后使用，以避免悬挂指针和使用已释放内存的错误。
生命周期只是给特定引用的有效时间 命名 的方式。

当存在多个引用并且需要澄清它们彼此之间的 关联关系 时，命名变得重要。
impl <T> Vec<T> {
    // 稍作简化
    pub fn iter<'a>(&'a self) -> Iter<'a, T> {
        // [...]
    }
}
'a 用来 绑定 Vec 的生命周期和由 iter() 返回的 Iter 的生命周期。
通俗地说：由 iter() 返回的 Iter 不能超过创建它的 Vec 引用（&self）的生命周期。

这一点很重要：Vec::iter 返回的是 对 Vec 元素的引用。如果 Vec 被丢弃，迭代器返回的引用将无效。Rust 必须确保这种情况不会发生，而生命周期就是它用来实施这一规则的工具。

Rust 有一套称为 生命周期省略规则 的规则
在很多情况下允许你省略显式的生命周期注解。
impl <T> Vec<T> {
    pub fn iter(&self) -> Iter<'_, T> {
        // [...]
    }
}
Vec::iter() 的签名中没有显式的生命周期参数。
省略规则意味着 iter() 返回的 Iter 的生命周期与 &self 引用的生命周期相关联。
你可以把 '_ 当作 占位符 来理解，代表 &self 引用的生命周期。




************ IMPORTANT *******************

1. Iterator和IntoIterator
    - IntoIterator 定义如何将一个对象转换成迭代器。
    - IntoIter 指定转换后得到的具体迭代器类型。（IntoIter只是命名习惯，不是 Rust 的固定类型）
    - Iterator 定义迭代器如何通过 next() 逐个产生元素。

    Iterator 最核心的东西就是一个方法： fn next(&mut self) -> Option<Self::Item>;
        - self要更新内部游标，所以是mut
        - 意思是：你每调用一次 next()，它就尝试给你下一个元素。没有元素了，就返回 None。

    IntoIterator：把一个对象变成迭代器，它背后对应的就是 IntoIterator trait。
        trait IntoIterator {
            type Item;
            type IntoIter: Iterator<Item = Self::Item>;

            fn into_iter(self) -> Self::IntoIter;
                - 含义：我可以把自己转换成一个迭代器。
                - 这里的 self 是按值传递的，所以 v 的所有权被转移了，后面不能再使用 v。
        }

    IntoIter：一个具体迭代器类型的名字。
        - let iter = v.into_iter();
        - 这个 iter 的实际类型是：std::vec::IntoIter<i32>


2. iter() 和 into_iter()

    对于一个let v = vec![10, 20, 30]; Rust有三种迭代方式：
        1. let iter = v.iter() ：     借用，不拿走所有权， 拿到的是元素的不可变引用 &T。
        2. let iter = v.iter_mut()    可变借用，不拿走所有权，拿到的是元素的可变引用 &mut T。
        3. let iter = v.into_iter()   拿走所有权，拿到的是元素本身 T，不是引用。


3. IntoIter 和 std::vec::IntoIter<T>
    IntoIterator trait 的定义：
    pub trait IntoIterator {
        type Item;
        type IntoIter: Iterator<Item = Self::Item>;

        fn into_iter(self) -> Self::IntoIter;
    }
    实现Trait时指定具体类型：type IntoIter = std::vec::IntoIter<i32>; 必须满足约束：std::vec::IntoIter<i32>: Iterator<Item = i32>
    - IntoIter：这里的 type IntoIter 并不是在使用一个已经存在的类型。而是在 定义一个关联类型，名字叫 IntoIter。
    - std::vec::IntoIter<T>：标准库提供的一个具体类型。


4. std::slice::Iter 和 std::vec::IntoIter

    它们都是 具体的迭代器类型，区别主要在于：一个借用数据，一个拥有数据。

    1. std::slice::Iter：切片迭代器
        - let v = vec![10, 20, 30];
        - let iter = v.iter();
        - iter的类型就是：std::slice::Iter<'_, i32>

        特点：
            - 不拿走 v 的所有权。
            - 通过引用访问元素。
            - 每次 next() 返回 Option<&i32>。

    2. std::vec::IntoIter：Vec 的所有权迭代器
        - let v = vec![10, 20, 30];
        - let iter = v.into_iter();
        - iter的类型是：std::vec::IntoIter<i32>

        特点：
            - 拿走 v 的所有权。
            - 自己拥有 Vec 中的元素。
            - 每次 next() 返回 Option<i32>。

    3. 它们两个都实现了 Iterator trait。
    - Iter：普通迭代器，通常表示借用遍历。
    - IntoIter：转换成迭代器，通常表示获取所有权。

*/
use ticket_fields::{TicketDescription, TicketTitle};

// TODO: Implement the `IntoIterator` trait for `&TicketStore` so that the test compiles and passes.
#[derive(Clone)]
pub struct TicketStore {
    tickets: Vec<Ticket>,
}

//  如何使用生命周期参数 'a，将迭代器返回的元素引用与 TicketStore 的借用关联起来。


// - impl<'a> 声明一个生命周期参数 'a，类似于 impl<T> 声明一个类型参数 T。
// - &'a TicketStore 表示一个生命周期为 'a 的 TicketStore 不可变引用。
impl<'a> IntoIterator for &'a TicketStore {

    // 表示迭代器返回的每个 Ticket 引用，都与 TicketStore 的借用共享同一个生命周期参数。
    type Item = &'a Ticket;

    // 注意这里的第二个泛型参数是 Ticket，不是 &'a Ticket: 为 std::slice::Iter 自己就会产生引用
    type IntoIter = std::slice::Iter<'a, Ticket>;

    // self按值传递，但是： Self 是 &'a TicketStore
    // 按值传递的是引用本身，原来的 TicketStore 仍然拥有所有数据。
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/*
在 IntoIterator 的实现中，需要在多个关联类型定义之间共享同一个生命周期参数，无法依靠函数签名的省略规则来表达这种关系。

impl<'a> IntoIterator for &'a TicketStore {
    //                      ^^ 输入引用的生命周期

    type Item = &'a Ticket;
    //           ^^ 元素引用的生命周期

    type IntoIter = std::slice::Iter<'a, Ticket>;
    //                                ^^ 迭代器借用数据的生命周期
}

这三个 'a 将三者关联起来。

生命周期注解不会延长任何对象的存活时间，它只是告诉编译器这些引用之间存在什么关系。


*/


/*
IntoIter 是 IntoIterator trait 中定义的关联类型（Associated Type），只要满足它规定的约束，就可以使用任何具体类型。

pub trait IntoIterator {
    type Item;

    type IntoIter: Iterator<Item = Self::Item>;

    fn into_iter(self) -> Self::IntoIter;
}
拆开来看：
- type IntoIter 声明一个关联类型。
- : Iterator 要求这个类型实现 Iterator trait。
- <Item = Self::Item> 要求这个迭代器产生的元素类型与 IntoIterator 声明的 Item 一致。
满足这两个约束的类型都可以作为 IntoIter。





*/


#[derive(Clone, Debug, PartialEq)]
pub struct Ticket {
    pub title: TicketTitle,
    pub description: TicketDescription,
    pub status: Status,
}

#[derive(Clone, Debug, Copy, PartialEq)]
pub enum Status {
    ToDo,
    InProgress,
    Done,
}

impl TicketStore {
    pub fn new() -> Self {
        Self {
            tickets: Vec::new(),
        }
    }

    pub fn add_ticket(&mut self, ticket: Ticket) {
        self.tickets.push(ticket);
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Ticket> {
        self.tickets.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ticket_fields::test_helpers::{ticket_description, ticket_title};

    #[test]
    fn add_ticket() {
        let mut store = TicketStore::new();

        let ticket = Ticket {
            title: ticket_title(),
            description: ticket_description(),
            status: Status::ToDo,
        };
        store.add_ticket(ticket);

        let ticket = Ticket {
            title: ticket_title(),
            description: ticket_description(),
            status: Status::InProgress,
        };
        store.add_ticket(ticket);

        let tickets: Vec<&Ticket> = store.iter().collect();
        let tickets2: Vec<&Ticket> = (&store).into_iter().collect();
        assert_eq!(tickets, tickets2);
    }
}
