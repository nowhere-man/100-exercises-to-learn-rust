// 学习笔记：docs/04_traits/13_drop/learning.md
// 测试命令： cargo test --manifest-path exercises/04_traits/13_drop/Cargo.toml
/*
当我们引入析构器时，我们提到了drop函数：
- 回收对应类型的内存（即std::mem::size_of字节）
- 清理可能正在管理的任何额外资源（例如String的堆缓冲区）

步骤2. 就是Drop特性发挥作用的地方。
pub trait Drop {
    fn drop(&mut self);}
Drop特性是一种机制，让你为类型定义额外清理逻辑**，超出编译器自动为你做的部分。你在drop方法中放入的任何内容都会在值超出作用域时被执行。

谈论Copy特性时，我们说类型如果管理的资源超出了它在内存中占据的std::mem::size_of字节，就不能实现Copy。
你可能好奇：编译器怎么知道类型是否管理资源？ 没错：Drop特性的实现！如果你的类型有显式的Drop实现，编译器会认为你的类型附加了额外资源，并不允许你实现Copy。
(原文只讲了一个限制，还漏掉了另一个关键条件：结构体所有字段都必须实现 Copy。)





*/
// TODO: implement a so-called "Drop bomb": a type that panics when dropped
//  unless a certain operation has been performed on it.
//  You can see the expected API in the tests below.


pub struct DropBomb {
    flag: bool,
}

impl DropBomb {
    pub fn new() -> Self {
        DropBomb {  flag: true}
    }

    pub fn defuse(&mut self) {
        self.flag = false;
    }
}

impl Drop for DropBomb {
    fn drop(&mut self) {
        if self.flag {
            panic!("bomb")
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic]
    fn test_drop_bomb() {
        let bomb = DropBomb::new();
        // The bomb should panic when dropped
    }

    #[test]
    fn test_defused_drop_bomb() {
        let mut bomb = DropBomb::new();
        bomb.defuse();
        // The bomb should not panic when dropped
        // since it has been defused
    }
}
