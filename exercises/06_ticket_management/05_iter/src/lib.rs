// 学习笔记：docs/06_ticket_management/05_iter/learning.md
// 测试命令： cargo test --manifest-path exercises/06_ticket_management/05_iter/Cargo.toml

/*
IntoIterator 消耗 self 以创建一个迭代器。这样做的好处是：
    你可以从迭代器中获取拥有所有权的值。
例如，如果你在一个 Vec<Ticket> 上调用 .into_iter()，你会得到一个返回 Ticket 值的迭代器。
但这同时也是它的缺点：
    在调用了 .into_iter() 后，你不能再使用原来的集合。
很多时候，你希望在不消耗集合的情况下遍历它，而是查看对值的引用。 以 Vec<Ticket> 为例，你可能想要遍历 &Ticket 类型的值。

大多数集合都提供了一个名为 .iter() 的方法，它返回一个迭代器，该迭代器提供对集合元素的引用。
let numbers: Vec<u32> = vec![1, 2];
// 在这里，`n` 的类型为 `&u32`
for n in numbers.iter() {
    // [...]
}
这种模式可以通过为集合的引用实现 IntoIterator 来简化。
在上面的例子中，那就是 &Vec<Ticket>。 标准库就是这样做的，所以以下代码能够工作：
let numbers: Vec<u32> = vec![1, 2];
// 在这里，`n` 的类型为 `&u32`
// 我们不必显式地调用 `.iter()`
// 在 `for` 循环中直接使用 `&numbers` 就足够了
for n in &numbers {
    // [...]
}
通常情况下，提供两种选项是惯用的做法：
    为集合的引用实现 IntoIterator。
    提供一个 .iter() 方法，它返回一个迭代器，该迭代器提供对集合元素的引用。
前者在 for 循环中更为方便，后者则更加明确，可以在其他上下文中使用。

*/
use ticket_fields::{TicketDescription, TicketTitle};

// TODO: Provide an `iter` method that returns an iterator over `&Ticket` items.
//
// Hint: just like in the previous exercise, you want to delegate the iteration to
//   the `Vec<Ticket>` field in `TicketStore`. Look at the standard library documentation
//   for `Vec` to find the right type to return from `iter`.
#[derive(Clone)]
pub struct TicketStore {
    tickets: Vec<Ticket>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ticket {
    title: TicketTitle,
    description: TicketDescription,
    status: Status,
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

    /*
    同一个 store 要遍历两遍，而且收集的是 &Ticket。这给了你两个线索：
     1. 参数用 &self。 调用 store.iter() 时，方法只借用 store，所以第二行还能继续用它。
     2. 直接调用 self.tickets.iter()。 self 是外层的 TicketStore，self.tickets 才是装工单的 Vec<Ticket>。这个 Vec 已经能借用自己的元素来迭代，你只需要把它创建的迭代器返回出去。


     std::slice::Iter<'_, Ticket> 是遍历切片的迭代器。
     切片可以理解成对一段连续元素的借用视图。
     Vec<Ticket> 可以借出它的元素作为切片，所以这里的迭代器类型在 std::slice 下面。
     - Ticket 是被遍历的元素类型。这个 Iter 每次产出的是 &Ticket，所以 next() 返回 Option<&Ticket>。
     - '_ 让编译器推断生命周期，也就是这个借用能用多久。这里返回的迭代器借自 &self，所以它和它产出的引用都不能比这次借用活得更久。
     */
    pub fn iter(&self) -> std::slice::Iter<'_, Ticket> {
        self.tickets.iter()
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

        let tickets: Vec<&Ticket> = store.iter().collect();
        let tickets2: Vec<&Ticket> = store.iter().collect();
        assert_eq!(tickets, tickets2);
    }
}
