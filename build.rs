//! 把编目表与手写的中文函数逐项对齐。缺页、重号、错题都会中止构建。
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fmt::Write;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=data/contents.tsv");
    println!("cargo:rerun-if-changed=data/volumes.tsv");
    println!("cargo:rerun-if-changed=src/books");
    let mut volumes = Vec::new();
    for line in include_str!("data/volumes.tsv").lines() {
        let mut fields = line.split('\t');
        let volume = fields.next().unwrap().parse::<usize>().unwrap();
        let pages = fields.next().unwrap().parse::<usize>().unwrap();
        let url = fields.next().unwrap();
        assert_eq!(volume, volumes.len() + 1);
        assert!(
            url.starts_with("https://upload.wikimedia.org/wikipedia/commons/")
                && url.ends_with(".pdf")
        );
        assert!(pages > 0 && fields.next().is_none());
        volumes.push((pages, url));
    }
    assert_eq!(volumes.len(), 20);

    let mut sections = BTreeMap::new();
    let mut modules = BTreeSet::new();
    for entry in fs::read_dir("src/books").unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|s| s != "rs") || path.ends_with("mod.rs") {
            continue;
        }
        let module = path.file_stem().unwrap().to_str().unwrap();
        modules.insert(module.to_owned());
        let file = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        let mut start = 1;
        for section in file.trim_end().split("\n}\n\n") {
            let raw = section.strip_suffix("\n}").unwrap_or(section);
            let (docs, body) = raw
                .split_once("\npub fn ")
                .unwrap_or_else(|| panic!("{module}:{start} 函数格式有误"));
            let mut docs = docs
                .lines()
                .map(|l| l.strip_prefix("/// ").expect("说明必须写在函数上方"));
            let (id, title) = docs.next().unwrap().split_once(' ').unwrap();
            let mut choice = None;
            let mut note = "";
            for doc in docs {
                if let Some(labels) = doc.strip_prefix("换一笔 | ") {
                    let (a, b) = labels.split_once(" | ").unwrap();
                    assert!(choice.is_none() && !a.is_empty() && !b.is_empty() && a != b);
                    choice = Some((a, b));
                } else {
                    assert!(note.is_empty());
                    note = doc;
                }
            }
            let (name, rest) = body.split_once('(').unwrap();
            let (arg, _) = rest
                .split_once(") -> String {")
                .unwrap_or_else(|| panic!("检查 {module}::{name} 的签名"));
            let path = format!("books::{module}::{name}");
            let call = if choice.is_some() {
                assert!(arg.ends_with(": bool"), "{id}");
                path
            } else {
                assert!(arg.is_empty(), "{id}");
                format!("|_| {path}()")
            };
            let code = format!("pub fn {body}\n}}");
            let fields = format!(
                "name:{name:?}, line:{start}, code:{code:?}, note:{note:?}, choice:{choice:?}, call:{call}"
            );
            assert!(
                sections
                    .insert(id.to_owned(), (module.to_owned(), title.to_owned(), fields))
                    .is_none(),
                "重复编号 {id}"
            );
            start += raw.lines().count() + 2;
        }
    }

    let mut table = String::from("pub static WORKS: &[Work] = &[\n");
    let (mut v, mut n, mut last_page) = (0, 0, 0);
    let mut used = BTreeSet::new();
    for line in include_str!("data/contents.tsv").lines() {
        let mut columns = line.split('\t');
        let id = columns.next().unwrap();
        let book = columns.next().unwrap();
        let page = columns.next().unwrap().parse::<usize>().unwrap();
        let title = columns.next().unwrap();
        assert!(columns.next().is_none() && !title.is_empty() && !book.is_empty());
        let module: String = book.chars().filter(|c| c.is_alphanumeric()).collect();
        assert!(modules.contains(&module), "缺少模块 {module}");
        used.insert(module.clone());
        let vol = id.split_once('.').unwrap().0.parse::<usize>().unwrap();
        if vol != v {
            assert_eq!(vol, v + 1);
            v = vol;
            n = 0;
            last_page = 0;
        }
        n += 1;
        assert_eq!(id, format!("{v}.{n:02}"));
        let (pages, url) = volumes[v - 1];
        assert!(
            page > 0 && page >= last_page && page <= pages,
            "{id} 页码异常"
        );
        last_page = page;
        let (actual_module, actual_title, fields) = sections
            .remove(id)
            .unwrap_or_else(|| panic!("缺少 {book} {id} {title}"));
        assert_eq!(module, actual_module, "{id}");
        assert_eq!(title, actual_title, "{id}");
        let scan = format!("{url}#page={page}");
        writeln!(
            table,
            "Work {{ id:{id:?}, volume:{v}, number:{n}, book:{book:?}, module:{module:?}, \
             title:{title:?}, page:{page}, scan:{scan:?}, {fields} }},"
        )
        .unwrap();
    }
    assert_eq!(v, volumes.len(), "目录卷数不全");
    assert_eq!(used, modules, "目录与源码模块不一致");
    assert!(sections.is_empty(), "未编目 {:?}", sections.keys());
    table.push_str("];\n");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("catalog.rs"),
        table,
    )
    .unwrap();
}
