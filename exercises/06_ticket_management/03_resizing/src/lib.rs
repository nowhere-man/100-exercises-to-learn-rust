// 学习笔记：docs/06_ticket_management/03_resizing/learning.md
// 测试命令： cargo test --manifest-path exercises/06_ticket_management/03_resizing/Cargo.toml

/*
如果尝试在一个已经达到最大容量的Vec中插入一个元素会发生什么？
这时，Vec将会自动扩容。
它会向分配器请求一块新的（更大）堆内存，将所有元素复制过去，并释放旧的内存空间。

这个操作可能会比较昂贵，因为它涉及到了新的内存分配及现有所有元素的复制过程。

Vec::with_capacity

如果你对将要在Vec中存储多少个元素有个大概的预估，可以使用Vec::with_capacity方法预先分配足够的内存。
这可以在Vec增长时避免新的内存分配操作，但如果你高估了实际使用量，也可能造成内存浪费。

这需要根据具体情况具体分析权衡。

*/
#[cfg(test)]
mod tests {
    #[test]
    fn resizing() {
        let mut v = Vec::with_capacity(2);
        v.push(1);
        v.push(2); // max capacity reached
        assert_eq!(v.capacity(), 2);

        v.push(3); // beyond capacity, needs to resize

        // Can you guess what the new capacity will be?
        // Beware that the standard library makes no guarantees about the
        // algorithm used to resize the vector, so this may change in the future.
        assert_eq!(v.capacity(), 4);
        v.push(4);
        v.push(5);
        assert_eq!(v.capacity(), 8);
    }
}
