// 学习笔记：docs/06_ticket_management/15_hashmap/learning.md
// 测试命令： cargo test --manifest-path exercises/06_ticket_management/15_hashmap/Cargo.toml

/*
use std::collections::HashMap;

// 类型推导允许我们省略显式的类型签名（在这个例子中将是 `HashMap<String, String>`）。
let mut book_reviews = HashMap::new();

book_reviews.insert(
    "哈克贝利·费恩历险记".to_string(),
    "我最喜欢的书.".to_string(),
);
HashMap 通过键值对工作。它对两者都具有泛型性：K 是键类型的泛型参数，而 V 是值类型的泛型参数。
插入、检索和移除的预期成本是恒定的，即 O(1)。

虽然 HashMap 的结构定义上没有特征界限
// 略微简化
impl<K, V> HashMap<K, V>
where
    K: Eq + Hash,
{
    pub fn insert(&mut self, k: K, v: V) -> Option<V> {
        // [...]
    }
}
键的类型必须实现 Eq 和 Hash 特征。

pub trait Hash {
    // 必须实现的方法
    fn hash<H>(&self, state: &mut H)
       where H: Hasher;
}
你很少会手动实现 Hash，大多数时候你会通过派生来实现它：
#[derive(Hash)]
struct Person {
    id: u32,
    name: String,
}

HashMap 必须能够比较键的相等性。在处理哈希碰撞时这一点尤为重要——即两个不同的键哈希到相同的值。
你可能疑惑：这不是 PartialEq 特征的作用吗？
几乎！但 PartialEq 对于 HashMap 来说不够

因为它不保证自反性，即 a == a 总是 true。

例如，浮点数 (f32 和 f64) 实现了 PartialEq，但它们不满足自反性：f32::NAN == f32::NAN 是 false。

自反性对于 HashMap 正确工作至关重要：没有它，你将无法使用插入时的相同键从映射中检索值。

Eq 特征扩展了 PartialEq 并包含了自反性：
pub trait Eq: PartialEq {
    // 无新增方法
}
pub trait Eq: PartialEq {
    // 无新增方法
}

当你派生 PartialEq 时，也可以自动派生 Eq：
#[derive(PartialEq, Eq)]
struct Person {
    id: u32,
    name: String,
}

Eq 和 Hash 之间存在着隐含的约定：如果两个键相等，它们的哈希值也必须相等。

这对于 HashMap 正确工作至关重要。如果你破坏了这个约定，使用 HashMap 时将会得到不合逻辑的结果。


*/

// TODO: Replace `todo!()`s with the correct implementation.
//  Implement additional traits on `TicketId` if needed.

use std::collections::HashMap;
use std::ops::{Index, IndexMut};
use ticket_fields::{TicketDescription, TicketTitle};

#[derive(Clone)]
pub struct TicketStore {
    tickets: HashMap<TicketId, Ticket>,
    counter: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TicketId(u64);

#[derive(Clone, Debug, PartialEq)]
pub struct Ticket {
    pub id: TicketId,
    pub title: TicketTitle,
    pub description: TicketDescription,
    pub status: Status,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TicketDraft {
    pub title: TicketTitle,
    pub description: TicketDescription,
}

#[derive(Clone, Debug, Copy, PartialEq, Eq)]
pub enum Status {
    ToDo,
    InProgress,
    Done,
}

impl TicketStore {
    pub fn new() -> Self {
        Self {
            tickets: HashMap::new(),
            counter: 0,
        }
    }

    pub fn add_ticket(&mut self, ticket: TicketDraft) -> TicketId {
        let id = TicketId(self.counter);
        self.counter += 1;
        let ticket = Ticket {
            id,
            title: ticket.title,
            description: ticket.description,
            status: Status::ToDo,
        };
        self.tickets.insert(id, ticket);
        id
    }

    pub fn get(&self, id: TicketId) -> Option<&Ticket> {
        self.tickets.get(&id)
    }

    pub fn get_mut(&mut self, id: TicketId) -> Option<&mut Ticket> {
        self.tickets.get_mut(&id)
    }
}

impl Index<TicketId> for TicketStore {
    type Output = Ticket;

    fn index(&self, index: TicketId) -> &Self::Output {
        self.get(index).unwrap()
    }
}

impl Index<&TicketId> for TicketStore {
    type Output = Ticket;

    fn index(&self, index: &TicketId) -> &Self::Output {
        &self[*index]
    }
}

impl IndexMut<TicketId> for TicketStore {
    fn index_mut(&mut self, index: TicketId) -> &mut Self::Output {
        self.get_mut(index).unwrap()
    }
}

impl IndexMut<&TicketId> for TicketStore {
    fn index_mut(&mut self, index: &TicketId) -> &mut Self::Output {
        &mut self[*index]
    }
}

#[cfg(test)]
mod tests {
    use crate::{Status, TicketDraft, TicketStore};
    use ticket_fields::test_helpers::{ticket_description, ticket_title};

    #[test]
    fn works() {
        let mut store = TicketStore::new();

        let draft = TicketDraft {
            title: ticket_title(),
            description: ticket_description(),
        };
        let id = store.add_ticket(draft.clone());
        let ticket = &store[id];
        assert_eq!(draft.title, ticket.title);
        assert_eq!(draft.description, ticket.description);
        assert_eq!(ticket.status, Status::ToDo);

        let ticket = &mut store[id];
        ticket.status = Status::InProgress;

        let ticket = &store[id];
        assert_eq!(ticket.status, Status::InProgress);
    }
}
