// 学习笔记：docs/06_ticket_management/04_iterators/learning.md
// 测试命令： cargo test --manifest-path exercises/06_ticket_management/04_iterators/Cargo.toml
/*

// 对于 `Vec` 有效
let v = vec![1, 2, 3];
for n in &v {
    println!("{}", n);
}
// 对于数组也有效
let a: [u32; 3] = [1, 2, 3];
for n in a.iter() {
    println!("{}", n);
}

每次你在 Rust 中编写 for 循环时，编译器都会将其转换为如下代码：
let mut iter = IntoIterator::into_iter(&v);
loop {
    match iter.next() {
        Some(n) => {
            println!("{}", n);
        }
        None => break,
    }
}
loop 是除了 for 和 while 外的另一种循环结构。
loop 块会无限循环，除非你明确地使用 break 退出它。

IMPORTANT: 可以把迭代器理解成记录「下一个要取的元素」(而不是当前索引位置的下一个值)

next 方法来自 Iterator 特性。 Iterator 特性在 Rust 标准库中定义，为能够产生一系列值的类型提供了一个共享接口：
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}
Item 关联类型指定了由迭代器产生的值的类型。
next 返回序列中的下一个值。
如果有值返回，则返回 Some(value)；如果没有，则返回 None。

Notice:迭代器返回 None 并不能保证它已被耗尽。只有当迭代器实现了更严格的 FusedIterator 特性时，才会有此保证.
(
    None 表示这一次 next() 没有产出值。以后的 next() 会不会再产出值，取决于迭代器的实现。 Iterator 允许迭代器在返回 None 后恢复。FusedIterator 则多了一条保证：只要 next() 返回过一次 None，之后就一直返回 None。
)


IntoIterator 特性
并非所有类型都实现了 Iterator，但许多类型可以转换为实现了该特性的类型。
这就是 IntoIterator 特性的作用：
trait IntoIterator {
    type Item;
    type IntoIter: Iterator<Item = Self::Item>;
    fn into_iter(self) -> Self::IntoIter;
}
into_iter 方法消耗原始值并返回其元素的迭代器。
一个类型只能有一个 IntoIterator 的实现：对于 for 应该展开为什么形式不存在任何歧义。
一个小细节：任何实现了 Iterator 的类型也会自动实现 IntoIterator。它们只是从 into_iter 返回自己！

迭代迭代器有一个很好的副作用：设计上你不可能越界。
这让 Rust 能够从生成的机器代码中移除边界检查，从而加快迭代速度。
换言之，
let v = vec![1, 2, 3];
for n in v {
    println!("{}", n);
}
通常比
let v = vec![1, 2, 3];
for i in 0..v.len() {
    println!("{}", v[i]);
}
更快。当然，也有例外：编译器有时能证明即使手动索引也不会越界，因此也会移除边界检查。但一般而言，尽可能选择迭代而非索引。


 */



use ticket_fields::{TicketDescription, TicketTitle};

// TODO: Let's start sketching our ticket store!
//  First task: implement `IntoIterator` on `TicketStore` to allow iterating over all the tickets
//  it contains using a `for` loop.
//
// Hint: you shouldn't have to implement the `Iterator` trait in this case.
//   You want to *delegate* the iteration to the `Vec<Ticket>` field in `TicketStore`.
//   Look at the standard library documentation for `Vec` to find the right type
//   to return from `into_iter`.
#[derive(Clone)]
pub struct TicketStore {
    tickets: Vec<Ticket>,
}

/*
目标：让 TicketStore 支持 for ticket in store
关键是 TicketStore 负责提供迭代器，里面的 Vec<Ticket> 负责逐个取出工单

IntoIterator 要求你指定两个关联类型，也就是这个 trait 实现所选定的类型。
Item	    每次迭代产出什么？
IntoIter	into_iter() 返回哪种迭代器？

对于Vec的IntoIterator ：
    按值调用 Vec::into_iter 会取得 Vec 的所有权，迭代器随后从头到尾逐个移出元素。这里的元素类型 T 就是 Ticket。

可以把 self.tickets 交给 Vec 的 into_iter()。调用者拿到的迭代器每次 next() 返回 Option<Ticket>


collect相当于：
let mut tickets = Vec::new();
for ticket in store.clone() {
    tickets.push(ticket);
}
for 会自动调用 into_iter()。循环体负责把每张工单放进 Vec，而 .collect() 替你做了这一步。

 */
impl IntoIterator for TicketStore {
    type Item = Ticket;

    type IntoIter = std::vec::IntoIter<Ticket>;

    fn into_iter(self) -> Self::IntoIter {
        self.tickets.into_iter()
    }
}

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

        let tickets: Vec<_> = store.clone().into_iter().collect();
        assert_eq!(tickets, store.tickets);
    }
}
