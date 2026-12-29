// 学习笔记：docs/06_ticket_management/10_slices/learning.md
// 测试命令： cargo test --manifest-path exercises/06_ticket_management/10_slices/Cargo.toml

/*

[T] 是类型为 T 的连续元素序列的切片。
它最常以引用形式 &[T] 出现。
有多种方式可以从 Vec 创建切片引用：

let numbers = vec![1, 2, 3];

// 通过索引语法
let slice: &[i32] = &numbers[..];


// 通过方法
let slice: &[i32] = numbers.as_slice();


// 或仅针对元素的子集
let slice: &[i32] = &numbers[1..];

//Deref复习：
    let r: &String = xxx;
    let x: &str = &s;
    这里 &String 可以自动解引用并转换为 &str，这是 Deref 在发挥作用。
    pub trait Deref {
        type Target: ?Sized;

        fn deref(&self) -> &Self::Target;
    }
    Deref 始终是通过引用访问目标类型，而不是创建一个新的目标类型值。

Vec 使用 [T] 作为目标类型实现了 Deref 特性，因此由于解引用强制转换，你可以在 Vec 直接使用切片方法：
let numbers = vec![1, 2, 3];

// 惊喜！“iter”并不是“Vec”上的方法！
// 它实际上是 “&[T]” 上的方法，但由于解引用强制，
// 你可以在 “Vec” 上直接调用它。
let sum: i32 = numbers.iter().sum();


let v: Vec<i32> = vec![1, 2, 3];
let slice: &[i32] = &v;
这里 &v 原本是 &Vec<i32>，但可以自动转换成 &[i32]。

&[T] 是一个宽指针，就像 &str 一样。它由指向切片第一个元素的指针和切片长度组成。

&Vec<T> 与 &[T] 的比较

    当你需要将 Vec 的不可变引用传递给函数时，优选 &[T] 而非 &Vec<T>。
    这使得函数能够接受任何形式的切片，而不一定是由 Vec 支持的。
    数组切片和 Vec 切片是相同类型：它们都是指向连续元素序列的宽指针。对于数组来说，指针指向栈而非堆，但在使用切片时这一点并不重要。
*/

// TODO: Define a function named `sum` that takes a reference to a slice of `u32` and returns the sum of all
//  elements in the slice.

pub fn sum(numbers: &[u32]) -> u32 {
    numbers.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty() {
        let v = vec![];
        assert_eq!(sum(&v), 0);
    }

    #[test]
    fn one_element() {
        let v = vec![1];
        assert_eq!(sum(&v), 1);
    }

    #[test]
    fn multiple_elements() {
        let v = vec![1, 2, 3, 4, 5];
        assert_eq!(sum(&v), 15);
    }

    #[test]
    fn array_slice() {
        let v = [1, 2, 3, 4, 5];
        assert_eq!(sum(&v), 15);
    }
}
