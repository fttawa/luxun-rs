//! 用同一份目录和同一组函数生成离线读本、单文件程序与可点击的分卷目录。
//! `--check` 只做内存中的逐字节比较。
#![forbid(unsafe_code)]

use luxun_rs::{VARIANTS, WORKS, Work};
use std::{
    env,
    fmt::Write as _,
    fs, io,
    path::{Path, PathBuf},
};

fn quoted(s: &str) -> String {
    // `<` 也要编码，保证即使文章含有 script 结束标签也不会提前结束数据块。
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' | '\u{0}'..='\u{1f}' | '\u{2028}' | '\u{2029}' => {
                write!(out, "\\u{:04x}", c as u32).unwrap()
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn reading(w: &Work) -> String {
    let mut row = format!(
        "{{\"id\":{},\"book\":{},\"title\":{},\"name\":{},\"page\":{},\"note\":{},",
        quoted(w.id),
        quoted(w.book),
        quoted(w.title),
        quoted(w.name),
        w.page,
        quoted(w.note)
    );
    let edition = |alt| format!("[{},{}]", quoted(&w.read(alt)), quoted(&w.program(alt)));
    if let Some((a, b)) = w.choice {
        write!(
            row,
            "\"labels\":[{},{}],\"views\":[{},{}]}}",
            quoted(a),
            quoted(b),
            edition(false),
            edition(true)
        )
        .unwrap();
    } else {
        write!(row, "\"views\":[{}]}}", edition(false)).unwrap();
    }
    row
}

fn routes() -> String {
    let mut groups = Vec::new();
    for line in include_str!("../edition/routes.tsv").lines() {
        let [name, note, list] = line.split('\t').collect::<Vec<_>>()[..] else {
            panic!("选读路径需要标题、引言和篇目");
        };
        let mut ids = Vec::new();
        for id in list.split_whitespace() {
            assert!(WORKS.iter().any(|w| w.id == id), "选读路径缺篇 {id}");
            let q = quoted(id);
            assert!(!ids.contains(&q), "路径内重复 {id}");
            ids.push(q);
        }
        assert!(!ids.is_empty());
        groups.push(format!(
            "{{\"name\":{},\"note\":{},\"ids\":[{}]}}",
            quoted(name),
            quoted(note),
            ids.join(",")
        ));
    }
    groups.join(",\n")
}

fn replace_once(s: &str, from: &str, to: &str) -> String {
    assert_eq!(s.matches(from).count(), 1, "请检查模板中的 {from}");
    s.replacen(from, to, 1)
}

fn html() -> String {
    let urls = WORKS
        .chunk_by(|a, b| a.volume == b.volume)
        .map(|v| quoted(v[0].scan.split_once('#').unwrap().0))
        .collect::<Vec<_>>();
    let json = format!(
        "{{\"variants\":{},\"volumes\":[{}],\"routes\":[{}],\"works\":[\n{}\n]}}",
        quoted(VARIANTS.trim()),
        urls.join(","),
        routes(),
        WORKS.iter().map(reading).collect::<Vec<_>>().join(",\n")
    );
    let mut result = include_str!("../edition/reader.html").to_owned();
    for (key, value) in [
        ("<!-- STYLE -->", include_str!("../edition/reader.css")),
        ("<!-- PRINT -->", include_str!("../edition/night.svg")),
        ("<!-- SCRIPT -->", include_str!("../edition/reader.js")),
        ("<!-- DATA -->", &json),
    ] {
        result = replace_once(&result, key, value);
    }
    result.replace("\r\n", "\n")
}

fn module(name: &str, code: &str) -> String {
    let mut out = format!("pub mod {name} {{\n");
    for line in code.lines() {
        if !line.is_empty() {
            out.push_str("    ");
        }
        out.push_str(line);
        out.push('\n');
    }
    out.push_str("}\n");
    out
}

fn single(root: &Path) -> io::Result<String> {
    // 在调用表里保留每篇原始源码，确保独立版的 `code` 连换行都与 Cargo 版相同。
    let mut books = String::new();
    for group in WORKS.chunk_by(|a, b| a.module == b.module) {
        let name = group[0].module;
        let code = fs::read_to_string(root.join(format!("src/books/{name}.rs")))?;
        books.push_str(&module(name, &code));
        books.push('\n');
    }
    let query = replace_once(
        include_str!("../src/query.rs"),
        "include_str!(\"../data/variants.txt\")",
        &format!("{:?}", VARIANTS.trim()),
    );
    let mut lib = include_str!("../src/lib.rs").to_string();
    for (from, to) in [
        ("pub mod books;", module("books", &books)),
        ("mod query;", module("query", &query)),
        (
            "include!(concat!(env!(\"OUT_DIR\"), \"/catalog.rs\"));",
            include_str!(concat!(env!("OUT_DIR"), "/catalog.rs")).to_owned(),
        ),
    ] {
        lib = replace_once(&lib, from, &to);
    }
    let cli = replace_once(
        include_str!("../src/main.rs"),
        "use luxun_rs::{WORKS, Work, lookup, search, select};",
        "",
    );
    let cli = replace_once(&cli, "#![forbid(unsafe_code)]", "");
    let cli = replace_once(
        &cli,
        "env!(\"CARGO_PKG_VERSION\")",
        &format!("{:?}", env!("CARGO_PKG_VERSION")),
    );
    let preface = "// 鲁迅全集.rs · 中文 Rust 文学改写，非原文。\n\
                   // rustc --edition=2024 鲁迅全集.rs -o luxun\n\
                   // 由 cargo run --example publish 生成。修改请在 src/books 下进行。\n";
    Ok(format!("{preface}{lib}\n{}", cli.trim_start()).replace("\r\n", "\n"))
}

fn chapter(items: &[Work]) -> String {
    let v = items[0].volume;
    let mut doc = format!(
        "# 第 {v} 卷\n\n[全书总目](../README.md) · [回到项目](../../README.md)\n\n\
         本卷共 {} 个改写单元。篇名链接到 Rust 源码，◇ 表示可换一笔。末列为 1948 年扫描 PDF 的文件页序。\n",
        items.len()
    );
    for group in items.chunk_by(|a, b| a.book == b.book) {
        let first = &group[0];
        let path = format!("../../src/books/{}.rs", first.module);
        writeln!(
            doc,
            "\n## [{}]({path})\n\n编号 | 篇名 | 函数 | 文件页\n--- | --- | --- | ---",
            first.book
        )
        .unwrap();
        for w in group {
            let last = w.line
                + usize::from(!w.note.is_empty())
                + usize::from(w.choice.is_some())
                + w.code.lines().count();
            let mark = if w.choice.is_some() { " ◇" } else { "" };
            writeln!(
                doc,
                "{} | [{}]({path}#L{}-L{last}){mark} | `{}` | [{}]({})",
                w.id, w.title, w.line, w.name, w.page, w.scan
            )
            .unwrap();
        }
    }
    doc
}

fn publish(root: &Path, check: bool, name: &str, content: String) -> io::Result<()> {
    let file = root.join(name);
    if check {
        if fs::read(file)? != content.as_bytes() {
            return Err(io::Error::other(format!("{name} 已变动，请重新生成。")));
        }
    } else {
        fs::create_dir_all(file.parent().unwrap())?;
        fs::write(file, &content)?;
    }
    println!("{name}  {} 字节", content.len());
    Ok(())
}

fn main() -> io::Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let check = match &env::args().skip(1).collect::<Vec<_>>()[..] {
        [] => false,
        [arg] if arg == "--check" => true,
        _ => {
            return Err(io::Error::other(
                "用法：cargo run --example publish [-- --check]",
            ));
        }
    };
    publish(&root, check, "dist/鲁迅全集.html", html())?;
    publish(&root, check, "dist/鲁迅全集.rs", single(&root)?)?;
    for vol in WORKS.chunk_by(|a, b| a.volume == b.volume) {
        let path = format!("data/volumes/{:02}.md", vol[0].volume);
        publish(&root, check, &path, chapter(vol))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escape_script_and_controls() {
        assert_eq!(
            quoted("</script>\n\u{001c}\t\"\\\u{2028}树"),
            r#""\u003c/script>\n\u001c\t\"\\\u2028树""#
        );
    }

    #[test]
    fn all_editions_are_embedded() {
        let page = html();
        let mut parts = page.split("\"works\":[\n").nth(1).unwrap().lines();
        for w in WORKS {
            let row = parts.next().unwrap();
            for alt in [false, true] {
                assert!(row.contains(&quoted(&w.read(alt))), "{}", w.id);
                assert!(row.contains(&quoted(&w.program(alt))), "{}", w.id);
            }
        }
        assert_eq!(parts.next().unwrap(), "]}");
    }
}
