//! 《鲁迅全集》的可执行读本。目录与源码随程序一起编译，运行不读取文件。
//!
//! ```
//! use luxun_rs::{books::呐喊, get};
//! let work = get(1, 27).unwrap();
//! assert_eq!(work.read(false), 呐喊::字缝(false));
//! assert!(work.read(true).contains("仁义道德"));
//! ```
#![forbid(unsafe_code)]

pub mod books;

/// 一个改写单元，可能是一篇、一章、一幕或一组短札。
#[derive(Clone, Copy, Debug)]
pub struct Work {
    pub id: &'static str,
    pub volume: usize,
    pub number: usize,
    pub book: &'static str,
    pub module: &'static str,
    pub title: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    /// 1948 年扫描文件中的页序（从 1 开始）。
    pub page: usize,
    pub scan: &'static str,
    pub line: usize,
    pub code: &'static str,
    /// 两种读法的标签。第一种是默认读法。
    pub choice: Option<(&'static str, &'static str)>,
    call: fn(bool) -> String,
}

impl Work {
    /// `true` 选择「换一笔」。没有第二种写法的篇目总是返回默认结果。
    pub fn read(&self, alternate: bool) -> String {
        (self.call)(alternate)
    }

    /// 可用 rustc --edition=2024 直接编译的程序。
    pub fn program(&self, alternate: bool) -> String {
        let arg = if self.choice.is_some() {
            alternate.to_string()
        } else {
            String::new()
        };
        format!(
            "// {} 《{}》 · {}\n{}\n\nfn main() {{\n    println!(\"{{}}\", {}({}));\n}}\n",
            self.id, self.book, self.title, self.code, self.name, arg
        )
    }
}

include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

/// 卷号和卷内顺序号从 1 开始。
pub fn get(volume: usize, number: usize) -> Option<&'static Work> {
    WORKS
        .binary_search_by_key(&(volume, number), |w| (w.volume, w.number))
        .ok()
        .map(|i| &WORKS[i])
}

mod query;
pub use query::{VARIANTS, key, lookup, search, select};
