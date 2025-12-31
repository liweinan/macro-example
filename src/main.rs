use tokio_simple_macro::{log_entry, measure_time, show_streams};

#[tokio::main]
async fn main() {
    println!("=== 属性宏示例 ===\n");

    // 示例 1: log_entry - 添加日志并打印参数
    example_with_log(42, "hello".to_string());

    // 示例 2: measure_time - 测量执行时间
    let result = example_with_timing().await;
    println!("函数返回值: {}\n", result);

    // 示例 3: 组合使用多个宏
    let result2 = example_combined(100, 200).await;
    println!("组合宏返回值: {}\n", result2);
}

// 示例 1: 带日志的属性宏，会打印函数参数
#[log_entry("进入示例函数")]
fn example_with_log(num: i32, text: String) {
    println!("这是使用 log_entry 宏的函数");
    println!("处理参数: num={}, text={}", num, text);
}

// 示例 2: 测量执行时间的属性宏
#[measure_time]
async fn example_with_timing() -> i32 {
    tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
    100
}

// 示例 3: 组合使用多个宏
#[log_entry("组合示例函数")]
#[measure_time]
async fn example_combined(a: i32, b: i32) -> i32 {
    tokio::time::sleep(tokio::time::Duration::from_millis(300)).await;
    a + b
}

// 示例 4: show_streams 宏 - 调试用，显示 TokenStream 信息
// 编译时会打印调试信息，可以传入 "verbose" 或 "v" 查看详细信息
// 这些函数仅用于演示宏功能，不会被调用
#[allow(dead_code)]
#[allow(unused_variables)]
#[show_streams(verbose)]
fn debug_example(_x: i32, _y: String) -> bool {
    println!("调试用函数");
    true
}

// 也可以不带参数使用
#[allow(dead_code)]
#[show_streams]
async fn debug_async_example(_value: i32) -> i32 {
    _value * 2
}

