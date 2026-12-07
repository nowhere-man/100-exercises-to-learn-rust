// 学习笔记：docs/04_traits/06_str_slice/learning.md
// 测试命令： cargo test --manifest-path exercises/04_traits/06_str_slice/Cargo.toml


/*
通过将原始文本包含在双引号中，你可以定义一个字符串字面量：
let s = "hello, world!";
s 的类型是 &str，即指向字符串切片的引用。


&str 和 String 是不同的类型——它们不能互换。 内存布局也不一样：
- String： ptr（指向数据区的首地址），len，cap
- &str： ptr（指向数据区的地址，位置由定义决定），len

&str 是对字符串的一个视图，是对存储在别处的 UTF-8 字节序列的引用。
let mut s = String::with_capacity(5);
s.push_str("hello");
let slice: &str = &s[1..];

此时slice的prt指向s的数据区的e所在的地址， s永远指向的是h的所在的数据区的首地址


slice 并不拥有数据，它只是指向数据：它是对 String 堆分配数据的引用。

当 slice 被丢弃时，堆分配的数据不会被释放，因为它仍由 s 所拥有。

这就是为什么 slice 没有 容量 字段的原因：它不拥有数据，所以不需要知道为数据分配了多少空间；它只关心它所引用的数据。


&str 与 &String 的区别
优先使用 &str 而不是 &String。

&String 借用一个 String 对象；`&str` 借用一段 UTF-8 文本。 后者不要求这段文本一定由 String 管理，也可以只借用字符串的一部分。

impl Ticket {
    fn title_as_string(&self) -> &String {
        &self.title
    }

    fn title_as_str(&self) -> &str {
        self.title.as_str()
    }
}

第一个返回类型要求：“我返回的引用必须指向一个现存的 String 对象。”

第二个只要求：“我返回的引用指向一段有效的 UTF-8 文本。”这段文本可以来自 String，也可以来自字符串字面量，比如 "hello"；字面量本身就能提供 &str，不需要先创建 String

*/

// TODO: Re-implement `Ticket`'s accessor methods. This time return a `&str` rather than a `&String`.

pub struct Ticket {
    title: String,
    description: String,
    status: String,
}

impl Ticket {
    pub fn new(title: String, description: String, status: String) -> Ticket {
        if title.is_empty() {
            panic!("Title cannot be empty");
        }
        if title.len() > 50 {
            panic!("Title cannot be longer than 50 bytes");
        }
        if description.is_empty() {
            panic!("Description cannot be empty");
        }
        if description.len() > 500 {
            panic!("Description cannot be longer than 500 bytes");
        }
        if status != "To-Do" && status != "In Progress" && status != "Done" {
            panic!("Only `To-Do`, `In Progress`, and `Done` statuses are allowed");
        }

        Ticket {
            title,
            description,
            status,
        }
    }

    pub fn title(&self) -> &str {
        self.title.as_str()  // as_str() 直接把 String 中的文本作为 &str 返回。
    }

    pub fn description(&self) -> &str {
        &self.description   // String 支持解引用到 str，编译器在这个位置自动把 &String 转换为 &str，这叫解引用强制转换（deref coercion）。
    }

    pub fn status(&self) -> &str {
        self.status.as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{valid_description, valid_title};
    use std::any::{Any, TypeId};

    #[test]
    fn test_type() {
        let ticket = Ticket::new(valid_title(), valid_description(), "To-Do".to_string());
        // Some dark magic to verify that you used the expected return types
        assert_eq!(TypeId::of::<str>(), ticket.title().type_id());
        assert_eq!(TypeId::of::<str>(), ticket.description().type_id());
        assert_eq!(TypeId::of::<str>(), ticket.status().type_id());
    }
}
