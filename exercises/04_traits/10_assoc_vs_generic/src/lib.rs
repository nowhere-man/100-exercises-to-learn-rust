// 学习笔记：docs/04_traits/10_assoc_vs_generic/learning.md
// 测试命令： cargo test --manifest-path exercises/04_traits/10_assoc_vs_generic/Cargo.toml

/*
重新审视的两个特性From和Deref的定义：
trait From<T> {
    fn from(value: T) -> Self;}
trait Deref {
    type Target;
    fn deref(&self) -> &Self::Target;}

先把它们分成两件事理解：
    - From：给我一个输入值，我把它转换成目标类型的值。
    - Deref：通过当前对象，借用它所指向的数据。

let s = String::from("hello"); // From：创建一个 String
let text: &str = &s;           // Deref：借用这个 String 中的文本
第一句创建了拥有文本的字符串；第二句没有创建新字符串，只是让你读取已有文本。
trait From<T> {
    fn from(value: T) -> Self;
}
其中：
- T：输入类型。
- Self：实现这个 trait 的类型，也就是输出类型。
- value: T：按值接收输入。
- -> Self：返回一个目标类型的值。
它定义的是 T → Self 的转换。 至于转换要不要分配内存、复制数据，由实现决定

再看 Deref：
trait Deref {
    type Target;
    fn deref(&self) -> &Self::Target;
}
其中：
- Self：实现这个 trait 的类型。
- Target：该类型声明的“解引用目标类型”。
- &self：借用当前对象。
- -> &Self::Target：返回对目标数据的引用。
它提供的是 &Self → &Target 的借用访问，不是创建一个新的 Target，也不拿走 Self 的所有权。

From<T>       // T 是 trait 的泛型参数
type Target;  // Target 是 trait 的关联类型
区别在于：
- 同一个目标类型可以实现多种来源的 From，例如 From<u8>、`From<u16>`。
- 一个类型实现 Deref 时，确定一个 Target。例如 String 的解引用目标是 str。

以现在先记住这张表：
                From	                       Deref
核心目的	     转换出一个目标类型的值	       借用访问目标数据
输入	             T	                       &Self
输出	            Self	                   &Self::Target


&Self::Target
可以拆成两部分：&(Self::Target)
Self::Target 是一个类型。
& 表示对这个类型的共享引用。
这里的 :: 用来访问当前类型的关联类型，不是访问对象字段的 .

Deref使用相关类型的原因，Target。相关类型是由特性实现唯一确定的。因为你不能实现Deref超过一次，你只能为给定类型指定一个Target，不会有歧义。
另一方面，你可以为类型多次实现From，只要输入类型不同即可。
这可行，因为From<u16>和From<u32>被视为不同特性。没有歧义：编译器可以根据转换值的类型决定使用哪个实现。



案例分析：
考虑标准库中的Add特性：

trait Add<RHS = Self> {
    type Output;
    fn add(self, rhs: RHS) -> Self::Output;}

它使用了两种机制：
    有一个泛型参数RHS，默认为Self
    有一个相关类型Output，加法的结果类型

RHS是一个泛型，允许不同类型相加在一起。例如，在标准库中你会发现这两个实现：
impl Add<u32> for u32 {
    type Output = u32;
    fn add(self, u32) -> u32 {
      [...]}
impl Add<&u32> for u32 {
    type Output = u32;
    fn add(self, &u32) -> u32 {
        [...]}

这让下面的代码可以编译：let x = 5u32 + &5u32 + 6u32

另一方面，加法结果的类型 Output，在左右操作数的类型确定后，也必须唯一确定。
总结：
- 当类型必须为给定实现时使用相关类型。
- 当想允许同一类型有**多个实现时使用泛型，输入类型不同。


Rhs：允许同一个左边类型，支持多种右边类型。
Output：一旦选定某份实现，这份实现的结果类型就固定了。标准库也不要求结果一定与操作数同类型，比如时间加时长可以得到时间。
*/



// TODO: Define a new trait, `Power`, that has a method `power` that raises `self`
//  to the power of `n`.
//  The trait definition and its implementations should be enough to get
//  the tests to compile and pass.
//
// Recommendation: you may be tempted to write a generic implementation to handle
// all cases at once. However, this is fairly complicated and requires the use of
// additional crates (i.e. `num-traits`).
// Even then, it might be preferable to use a simple macro instead to avoid
// the complexity of a highly generic implementation. Check out the
// "Little book of Rust macros" (https://veykril.github.io/tlborm/) if you're
// interested in learning more about it.
// You don't have to though: it's perfectly okay to write three separate
// implementations manually. Venture further only if you're curious.


trait Power<T> {
    fn power(&self, n:T) -> u32;
}

impl Power<u16> for u32 {
    fn power(&self, n:u16) -> u32 {
        let mut i = n;
        let mut result = 1;
        while i > 0 {
            result *= self;
            i -= 1;
        }
        result
    }
}

impl Power<u32> for u32 {
    fn power(&self, n:u32) -> u32 {
        let mut i = n;
        let mut result = 1;
        while i > 0 {
            result *= self;
            i -= 1;
        }
        result
    }
}

impl Power<&u32> for u32 {
    fn power(&self, n:&u32) -> u32 {
        let mut i = *n;
        let mut result = 1;
        while i > 0 {
            result *= self;
            i -= 1;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::Power;

    #[test]
    fn test_power_u16() {
        let x: u32 = 2_u32.power(3u16);
        assert_eq!(x, 8);
    }

    #[test]
    fn test_power_u32() {
        let x: u32 = 2_u32.power(3u32);
        assert_eq!(x, 8);
    }

    #[test]
    fn test_power_ref_u32() {
        let x: u32 = 2_u32.power(3u32);
        assert_eq!(x, 8);
    }
}
