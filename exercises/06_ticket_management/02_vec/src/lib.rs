// 学习笔记：docs/06_ticket_management/02_vec/learning.md
// 测试命令： cargo test --manifest-path exercises/06_ticket_management/02_vec/Cargo.toml

/*
Vec是标准库提供的一个可增长的数组类型。
你可以使用Vec::new函数创建一个空的向量：let mut numbers: Vec<u32> = Vec::new();
然后，你可以使用push方法向向量中添加元素：numbers.push(1);
新值会被追加到向量的末尾。
如果在创建时就知道元素值，也可以使用vec!宏来创建一个初始化的向量：let numbers = vec![1, 2, 3];

访问元素的语法与数组相同：let first = numbers[0];

索引必须是usize类型。
同样，你也可以使用get方法，它返回一个Option<&T>：
let numbers = vec![1, 2, 3];
assert_eq!(numbers.get(0), Some(&1));

访问同样进行了边界检查，复杂度为O(1)。


Vec是一个堆分配的数据结构。当你创建一个Vec时，它会在堆上分配内存来存储元素。
let mut numbers = Vec::with_capacity(3);
numbers.push(1);
numbers.push(2);
得到的内存布局如下：


      +---------+--------+----------+
栈        | 指针 | 长度 | 容量 |
          |  |  |   2    |    3     |
      +--|------+--------+----------+
         |
         |
         v
       +---+---+---+
堆:   | 1 | 2 | ? |
       +---+---+---+
Vec跟踪三件事：
指针,到你预留的堆区域。
长度，即向量中有多少个元素。
容量，即堆上预留空间能容纳的元素数量。

这个布局应该很眼熟：它和String完全一样！这不是巧合：String本质上在内部定义为字节的向量，即Vec<u8>：
pub struct String {
    vec: Vec<u8>,
}
       */

// Given a number `n`, return the `n+1`th number in the Fibonacci sequence.
//
// The Fibonacci sequence is defined as follows:
//
// - The first number of the sequence is 0.
// - The second number of the sequence is 1.
// - Every subsequent number is the sum of the two preceding numbers.
//
// So the sequence goes: 0, 1, 1, 2, 3, 5, 8, 13, 21, and so on.
//
// We expect `fibonacci(0)` to return `0`, `fibonacci(1)` to return `1`,
// `fibonacci(2)` to return `1`, and so on.
pub fn fibonacci(n: u32) -> u32 {
    let n = n as usize;
    let mut numbers = vec![0, 1];

    for i in 2..=n {
        let next = numbers[i - 1] + numbers[i - 2];
        numbers.push(next);
    }

    numbers[n]
}

#[cfg(test)]
mod tests {
    use crate::fibonacci;

    #[test]
    fn first() {
        assert_eq!(fibonacci(0), 0);
    }

    #[test]
    fn second() {
        assert_eq!(fibonacci(1), 1);
    }

    #[test]
    fn third() {
        assert_eq!(fibonacci(2), 1);
    }

    #[test]
    fn tenth() {
        assert_eq!(fibonacci(10), 55);
    }

    #[test]
    fn thirtieth() {
        assert_eq!(fibonacci(30), 832040);
    }
}
