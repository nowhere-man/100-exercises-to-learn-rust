// 学习笔记：docs/06_ticket_management/01_arrays/learning.md
// 测试命令： cargo test --manifest-path exercises/06_ticket_management/01_arrays/Cargo.toml


/*
Rust 中的数组是固定大小、元素类型相同的集合。
// 数组类型语法：[ <类型> ; <元素数量> ]
let numbers: [u32; 3] = [1, 2, 3];

你可以使用方括号访问数组的元素：
let first = numbers[0];
let second = numbers[1];
let third = numbers[2];
索引必须为 usize类型。数组是从零开始索引的

如果你试图访问越界的元素，Rust 会引发恐慌.
这是通过边界检查在运行时强制执行的。它会带来一点性能开销，但也是 Rust 防止缓冲区溢出的方式。
在某些场景下，Rust 编译器可以优化掉边界检查，特别是涉及到迭代器时——我们稍后会详细讨论这一点。

如果你不想触发恐慌，可以使用 get 方法，它返回 Option<&T>：
let numbers: [u32; 3] = [1, 2, 3];
assert_eq!(numbers.get(0), Some(&1));
// 如果尝试访问越界索引，你会得到 `None` 而不是恐慌。
assert_eq!(numbers.get(3), None);
由于数组的大小在编译时已知，编译器可以将数组分配在栈上。如果运行以下代码：
换句话说，数组的大小是 std::mem::size_of::<T>() * N，其中 T 是元素的类型，N 是元素的数量。
你可以以 O(1) 时间复杂度访问和替换每个元素。

*/
// TODO: Flesh out the `WeekTemperatures` struct and its method implementations to pass the tests.

pub struct WeekTemperatures {
    pub temps: [Option<i32>; 7]
}

pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl WeekTemperatures {
    pub fn new() -> Self {
        Self { temps: [None; 7] }
    }

    pub fn get_temperature(&self, day: Weekday) -> Option<i32> {
        self.temps[day as usize]
    }

    pub fn set_temperature(&mut self, day: Weekday, temperature: i32) {
        self.temps[day as usize] = Some(temperature)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_temperature() {
        let mut week_temperatures = WeekTemperatures::new();

        assert_eq!(week_temperatures.get_temperature(Weekday::Monday), None);
        assert_eq!(week_temperatures.get_temperature(Weekday::Tuesday), None);
        assert_eq!(week_temperatures.get_temperature(Weekday::Wednesday), None);
        assert_eq!(week_temperatures.get_temperature(Weekday::Thursday), None);
        assert_eq!(week_temperatures.get_temperature(Weekday::Friday), None);
        assert_eq!(week_temperatures.get_temperature(Weekday::Saturday), None);
        assert_eq!(week_temperatures.get_temperature(Weekday::Sunday), None);

        week_temperatures.set_temperature(Weekday::Monday, 20);
        assert_eq!(week_temperatures.get_temperature(Weekday::Monday), Some(20));

        week_temperatures.set_temperature(Weekday::Monday, 25);
        assert_eq!(week_temperatures.get_temperature(Weekday::Monday), Some(25));

        week_temperatures.set_temperature(Weekday::Tuesday, 30);
        week_temperatures.set_temperature(Weekday::Wednesday, 35);
        week_temperatures.set_temperature(Weekday::Thursday, 40);
        week_temperatures.set_temperature(Weekday::Friday, 45);
        week_temperatures.set_temperature(Weekday::Saturday, 50);
        week_temperatures.set_temperature(Weekday::Sunday, 55);

        assert_eq!(week_temperatures.get_temperature(Weekday::Monday), Some(25));
        assert_eq!(
            week_temperatures.get_temperature(Weekday::Tuesday),
            Some(30)
        );
        assert_eq!(
            week_temperatures.get_temperature(Weekday::Wednesday),
            Some(35)
        );
        assert_eq!(
            week_temperatures.get_temperature(Weekday::Thursday),
            Some(40)
        );
        assert_eq!(week_temperatures.get_temperature(Weekday::Friday), Some(45));
        assert_eq!(
            week_temperatures.get_temperature(Weekday::Saturday),
            Some(50)
        );
        assert_eq!(week_temperatures.get_temperature(Weekday::Sunday), Some(55));
    }
}
