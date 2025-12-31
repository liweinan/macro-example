use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn, Pat};

/// 无操作属性宏：原样返回被装饰的项
/// 这是一个最简单的属性宏示例，用于演示属性宏的基本结构
#[proc_macro_attribute]
pub fn return_as_is(_attr: TokenStream, item: TokenStream) -> TokenStream {
    // attr 参数未使用，用 _ 前缀表示
    // 直接返回 item，不做任何修改
    item
}

/// 调试用属性宏：打印输入的 TokenStream 和解析后的 AST 信息
/// 参数说明：
/// - attr: 可以传入 "verbose" 来显示更详细的信息
#[proc_macro_attribute]
pub fn show_streams(attr: TokenStream, item: TokenStream) -> TokenStream {
    // 解析 attr 参数，判断是否需要详细输出
    let attr_str = attr.to_string();
    let verbose = attr_str.contains("verbose") || attr_str.contains("v");
    
    // 打印属性参数信息
    println!("=== show_streams 宏调试信息 ===");
    println!("属性参数 (attr): \"{}\"", attr_str);
    println!("详细模式: {}", verbose);
    
    // 尝试解析 item 为函数，以便提取更多信息
    if let Ok(input_fn) = syn::parse::<ItemFn>(item.clone()) {
        println!("函数名: {}", input_fn.sig.ident);
        println!("是否异步: {}", input_fn.sig.asyncness.is_some());
        println!("参数数量: {}", input_fn.sig.inputs.len());
        
        // 如果启用详细模式，打印参数详情
        if verbose {
            println!("--- 参数详情 ---");
            for (i, input) in input_fn.sig.inputs.iter().enumerate() {
                match input {
                    syn::FnArg::Receiver(_) => println!("  参数 {}: self", i),
                    syn::FnArg::Typed(pat_type) => {
                        // 提取参数名
                        let param_name = match &*pat_type.pat {
                            Pat::Ident(ident) => ident.ident.to_string(),
                            _ => quote!(#pat_type.pat).to_string(),
                        };
                        // 提取类型（只显示类型部分，不包含参数名）
                        // pat_type.ty 是 &Type 类型，直接引用它来生成类型字符串
                        let ty = &pat_type.ty;
                        let type_str = quote!(#ty).to_string();
                        println!("  参数 {}: {} (类型: {})", 
                            i, 
                            param_name, 
                            type_str
                        );
                    }
                }
            }
            // 打印返回类型信息
            match &input_fn.sig.output {
                syn::ReturnType::Default => println!("返回类型: ()"),
                syn::ReturnType::Type(_, ty) => {
                    println!("返回类型: {}", quote!(#ty).to_string());
                }
            }
        }
    }
    
    // 打印完整的 item TokenStream
    println!("完整项 (item): \"{}\"", item.to_string());
    println!("==============================\n");
    
    // 返回原 item，不做修改
    item
}

/// 为函数添加进入日志的属性宏，支持打印函数参数
/// 参数说明：
/// - attr: 可选的日志消息，如 #[log_entry("自定义消息")]
#[proc_macro_attribute]
pub fn log_entry(attr: TokenStream, item: TokenStream) -> TokenStream {
    // 解析属性参数，提取自定义日志消息
    let attr_str = attr.to_string();
    let message = if attr_str.is_empty() {
        "Entering function".to_string()
    } else {
        // 移除引号，提取消息内容
        attr_str.trim_matches('"').to_string()
    };

    // 使用 syn 解析 TokenStream 为函数 AST
    // parse_macro_input! 宏会在解析失败时自动生成友好的编译错误
    let input_fn = parse_macro_input!(item as ItemFn);
    
    // 提取函数的各个组成部分
    let fn_name = &input_fn.sig.ident;  // 函数名
    let fn_vis = &input_fn.vis;          // 可见性（pub 等）
    let fn_attrs = &input_fn.attrs;      // 其他属性
    let fn_sig = &input_fn.sig;          // 函数签名
    let fn_block = &input_fn.block;      // 函数体

    // 生成参数打印代码
    // 遍历函数参数，为每个参数生成打印语句
    let param_logs: Vec<_> = input_fn.sig.inputs.iter()
        .filter_map(|input| {
            match input {
                syn::FnArg::Receiver(_) => {
                    // 如果是 self 参数，生成打印语句
                    Some(quote! {
                        println!("  self: {:?}", &self);
                    })
                }
                syn::FnArg::Typed(pat_type) => {
                    // 提取参数名
                    if let Pat::Ident(ident) = &*pat_type.pat {
                        let param_name = &ident.ident;
                        // 为每个参数生成打印语句
                        Some(quote! {
                            println!("  {}: {:?}", stringify!(#param_name), #param_name);
                        })
                    } else {
                        None
                    }
                }
            }
        })
        .collect();

    // 使用 quote! 宏生成新的代码
    // quote! 允许我们使用 # 来插入变量，类似模板
    let expanded = quote! {
        // 保留原有的其他属性
        #(#fn_attrs)*
        // 保留可见性和函数签名
        #fn_vis #fn_sig {
            // 打印函数进入日志
            println!("[LOG] {}: {}", #message, stringify!(#fn_name));
            // 打印所有参数
            #(#param_logs)*
            // 执行原函数体
            #fn_block
        }
    };

    // 将生成的代码转换回 TokenStream
    TokenStream::from(expanded)
}

/// 为函数添加执行时间统计的属性宏
/// 支持同步和异步函数，自动检测函数类型并生成相应的计时代码
#[proc_macro_attribute]
pub fn measure_time(_attr: TokenStream, item: TokenStream) -> TokenStream {
    // 解析函数 AST
    let input_fn = parse_macro_input!(item as ItemFn);
    
    // 提取函数的各个组成部分
    let fn_vis = &input_fn.vis;          // 可见性
    let fn_attrs = &input_fn.attrs;      // 其他属性
    let fn_sig = &input_fn.sig;          // 函数签名
    let fn_name = &input_fn.sig.ident;   // 函数名
    let fn_block = &input_fn.block;      // 函数体

    // 检查函数签名中是否包含 async 关键字
    // asyncness 是一个 Option<Async>，Some 表示是异步函数
    let is_async = fn_sig.asyncness.is_some();

    // 根据函数类型生成不同的代码
    let expanded = if is_async {
        // 异步函数的处理：需要 await
        quote! {
            #(#fn_attrs)*
            #fn_vis #fn_sig {
                // 记录开始时间
                let start = std::time::Instant::now();
                // 将原函数体包装在 async move 块中并执行
                // 使用 move 确保捕获的变量所有权正确
                let result = async move {
                    #fn_block
                }.await;
                // 计算执行时间
                let duration = start.elapsed();
                // 打印耗时信息
                println!("[TIMING] {} 执行耗时: {:?}", stringify!(#fn_name), duration);
                // 返回原函数的返回值
                result
            }
        }
    } else {
        // 同步函数的处理：直接执行
        quote! {
            #(#fn_attrs)*
            #fn_vis #fn_sig {
                // 记录开始时间
                let start = std::time::Instant::now();
                // 执行原函数体
                let result = {
                    #fn_block
                };
                // 计算执行时间
                let duration = start.elapsed();
                // 打印耗时信息
                println!("[TIMING] {} 执行耗时: {:?}", stringify!(#fn_name), duration);
                // 返回原函数的返回值
                result
            }
        }
    };

    // 将生成的代码转换回 TokenStream
    TokenStream::from(expanded)
}

