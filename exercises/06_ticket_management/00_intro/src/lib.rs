// 学习笔记：docs/06_ticket_management/00_intro/learning.md
// 测试命令： cargo test --manifest-path exercises/06_ticket_management/00_intro/Cargo.toml

fn intro() -> &'static str {
    // TODO: fix me 👇
    "I'm ready to build a ticket management system!"
}

#[cfg(test)]
mod tests {
    use crate::intro;

    #[test]
    fn test_intro() {
        assert_eq!(intro(), "I'm ready to build a ticket management system!");
    }
}
