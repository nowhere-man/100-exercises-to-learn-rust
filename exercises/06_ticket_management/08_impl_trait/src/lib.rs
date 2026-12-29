// 学习笔记：docs/06_ticket_management/08_impl_trait/learning.md
// 测试命令： cargo test --manifest-path exercises/06_ticket_management/08_impl_trait/Cargo.toml

/*
impl Trait是一个特性

允许你在不指定类型名称的情况下返回类型。

你只需声明类型实现了哪些特征（trait），剩下的交给 Rust 解决。
在这种情况下，我们想返回一个对 Ticket 的引用的迭代器：

impl TicketStore {
    pub fn to_dos(&self) -> impl Iterator<Item = &Ticket> {
        self.tickets.iter().filter(|t| t.status == Status::ToDo)
    }
}
返回位置上的 impl Trait 不是 泛型参数。
泛型是函数调用者填充的类型占位符。具有泛型参数的函数是多态的：它可以被不同类型的调用，并且编译器会为每种类型生成不同的实现。

带有 impl Trait 的函数的返回类型在编译时是固定的，编译器会为其生成单一的实现。

这也是为什么 impl Trait 也被称作不透明返回类型：调用者不知道返回值的确切类型，只知道它实现了指定的特征（trait）。

但编译器知道确切的类型，这里不涉及多态。


RPIT 代表 "Return Position Impl Trait"，指的是在返回位置使用 impl Trait 的情况。


*/

// TODO: Implement the `in_progress` method. It must return an iterator over the tickets in
//  `TicketStore` with status set to `Status::InProgress`.
use ticket_fields::{TicketDescription, TicketTitle};

#[derive(Clone)]
pub struct TicketStore {
    tickets: Vec<Ticket>,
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

    pub fn in_progress(&self) -> impl Iterator<Item = &Ticket> {
        self.tickets.iter()
            .filter(|&ticket| ticket.status == Status::InProgress)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ticket_fields::test_helpers::{ticket_description, ticket_title};

    #[test]
    fn in_progress() {
        let mut store = TicketStore::new();

        let todo = Ticket {
            title: ticket_title(),
            description: ticket_description(),
            status: Status::ToDo,
        };
        store.add_ticket(todo);

        let in_progress = Ticket {
            title: ticket_title(),
            description: ticket_description(),
            status: Status::InProgress,
        };
        store.add_ticket(in_progress.clone());

        let in_progress_tickets: Vec<&Ticket> = store.in_progress().collect();
        assert_eq!(in_progress_tickets.len(), 1);
        assert_eq!(in_progress_tickets[0], &in_progress);
    }
}
