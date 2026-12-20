#![forbid(unsafe_code)]
use luxun_rs::{WORKS, Work, lookup, search, select};
use std::{
    env,
    io::{self, IsTerminal, Write},
    process::ExitCode,
};

const HELP: &str = "鲁迅全集.rs  ·  二十卷中文 Rust 读本

  luxun list [卷号或书名]     浏览目录，◇ 可以换一笔
  luxun 孔乙己                 运行一篇，也可用 1.28 或 呐喊 孔乙己
  luxun pair 1.27              并读源码、输出和出处
  luxun compare 秋夜           对照两种写法
  luxun code 1.27 --alt        导出独立程序，--alt 选第二种写法
  luxun find 闰土              检索题名、改写和札记
  luxun find rust:take         逐行检索 Rust 源码，区分大小写
  luxun all 野草               通读一集，省略范围则读全书
  luxun scan 1.27              输出扫描页链接

不加参数进入交互阅读。回车往后，p 往前，c 对照，s 看源码，q 退出。";

type Reply = Result<String, String>;
fn heading(w: &Work) -> String {
    format!("{}  《{}》 · {}", w.id, w.book, w.title)
}
fn item(w: &Work) -> String {
    format!(
        "{} {}  · {}",
        if w.choice.is_some() { "◇" } else { " " },
        heading(w),
        w.name
    )
}
fn one(query: &str) -> Result<&'static Work, String> {
    if query.is_empty() {
        return Err("请给出篇名或编号，例如 1.27。".into());
    }
    let hits = lookup(query);
    match hits.as_slice() {
        [] => Err(format!(
            "没有找到「{query}」。用 list 查看目录，或用 find 搜索改写。"
        )),
        [w] => Ok(*w),
        _ => Err(format!(
            "「{query}」匹配 {} 篇，请用编号选择。\n{}",
            hits.len(),
            hits.iter()
                .take(20)
                .map(|w| item(w))
                .collect::<Vec<_>>()
                .join("\n")
        )),
    }
}

fn read(w: &Work, cmd: &str, alt: bool) -> Reply {
    if (alt || cmd == "compare") && w.choice.is_none() {
        return Err(format!(
            "{} 只有一种写法。请在目录中选择带 ◇ 的篇目。",
            heading(w)
        ));
    }
    let title = heading(w);
    let label = w
        .choice
        .map(|(a, b)| format!("\n〔{}〕", if alt { b } else { a }))
        .unwrap_or_default();
    let result = || format!("{title}{label}\n\n{}", w.read(alt));
    Ok(match cmd {
        "scan" => w.scan.to_owned(),
        "code" => w.program(alt).trim_end().to_owned(),
        "compare" => {
            let (a, b) = w.choice.unwrap();
            format!(
                "{title}\n\n〔{a}〕\n{}\n\n〔换一笔 · {b}〕\n{}",
                w.read(false),
                w.read(true)
            )
        }
        "pair" => {
            let note = if w.note.is_empty() {
                String::new()
            } else {
                format!("\n\n{}", w.note)
            };
            format!(
                "{title}\n\n{}\n〔运行结果〕\n{}{note}\n\n扫描本第 {} 卷 · 文件第 {} 页\n{}",
                w.program(alt),
                w.read(alt),
                w.volume,
                w.page,
                w.scan
            )
        }
        _ => result(),
    })
}

fn dispatch(args: &[String]) -> Reply {
    let mut parts: Vec<_> = args.iter().map(String::as_str).collect();
    let alternate = parts.contains(&"--alt");
    parts.retain(|s| *s != "--alt");
    let command = parts.first().copied().unwrap_or("");
    if matches!(command, "-h" | "--help" | "help" | "?") {
        return Ok(HELP.into());
    }
    if command == "--version" {
        return Ok(format!("luxun {}", env!("CARGO_PKG_VERSION")));
    }
    let (cmd, query) = match command {
        "list" | "all" | "find" | "code" | "scan" | "run" | "pair" | "compare" => {
            (command, parts[1..].join(" "))
        }
        s if s.starts_with('-') => {
            return Err(format!("未知选项 {s}。请用 --help 查看用法。"));
        }
        _ => ("run", parts.join(" ")),
    };
    if alternate && !matches!(cmd, "run" | "code" | "pair") {
        return Err("--alt 适用于 run、code 和 pair。".into());
    }
    match cmd {
        "list" | "all" => {
            let works = select(&query);
            if works.is_empty() {
                return Err(format!("没有这卷或这本书「{query}」。"));
            }
            if cmd == "all" {
                return Ok(works
                    .iter()
                    .map(|w| format!("{}\n{}", heading(w), w.read(false)))
                    .collect::<Vec<_>>()
                    .join("\n\n"));
            }
            if query.is_empty() {
                let lines = WORKS
                    .chunk_by(|a, b| a.volume == b.volume)
                    .map(|vol| {
                        let books = vol
                            .chunk_by(|a, b| a.book == b.book)
                            .map(|b| format!("{}（{}）", b[0].book, b.len()))
                            .collect::<Vec<_>>();
                        format!("{:02}  {}", vol[0].volume, books.join("  "))
                    })
                    .collect::<Vec<_>>();
                return Ok(format!(
                    "{} 卷 · {} 篇 · {} 处可换一笔\n\n{}",
                    lines.len(),
                    WORKS.len(),
                    WORKS.iter().filter(|w| w.choice.is_some()).count(),
                    lines.join("\n")
                ));
            }
            Ok(works.iter().map(|w| item(w)).collect::<Vec<_>>().join("\n"))
        }
        "find" => {
            let hits = search(&query);
            if hits.is_empty() {
                return Err(format!("没有匹配「{query}」的内容。"));
            }
            Ok(hits
                .into_iter()
                .map(|(w, s)| format!("{}\n  {s}", item(w)))
                .collect::<Vec<_>>()
                .join("\n"))
        }
        _ => read(one(&query)?, cmd, alternate),
    }
}

fn interactive() -> io::Result<()> {
    let stdin = io::stdin();
    let mut out = io::stdout().lock();
    let mut i = WORKS
        .iter()
        .position(|w| w.title == "狂人日记")
        .unwrap_or(0);
    writeln!(out, "{HELP}\n\n{}", read(&WORKS[i], "run", false).unwrap())?;
    loop {
        write!(out, "\n{} › ", WORKS[i].id)?;
        out.flush()?;
        let mut input = String::new();
        if stdin.read_line(&mut input)? == 0 {
            break;
        }
        let q = input.trim();
        let reply = match q {
            "q" | "quit" => break,
            "" | "n" | "p" => {
                if q == "p" {
                    i = i.saturating_sub(1)
                } else {
                    i = (i + 1).min(WORKS.len() - 1)
                }
                read(&WORKS[i], "run", false)
            }
            "s" | "c" => read(&WORKS[i], if q == "s" { "pair" } else { "compare" }, false),
            _ => {
                let args = q.split_whitespace().map(str::to_string).collect::<Vec<_>>();
                let hit = dispatch(&args);
                if hit.is_ok() {
                    let mut it = args
                        .iter()
                        .map(String::as_str)
                        .filter(|s| *s != "--alt")
                        .peekable();
                    if matches!(
                        it.peek(),
                        Some(&("run" | "code" | "compare" | "scan" | "pair"))
                    ) {
                        it.next();
                    }
                    if let Ok(w) = one(&it.collect::<Vec<_>>().join(" ")) {
                        i = WORKS.partition_point(|x| {
                            (x.volume, x.number) < (w.volume, w.number)
                        });
                    }
                }
                hit
            }
        };
        writeln!(out, "{}", reply.unwrap_or_else(|s| s))?;
    }
    Ok(())
}

fn run() -> io::Result<ExitCode> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() {
        if io::stdin().is_terminal() && io::stdout().is_terminal() {
            interactive()?;
        } else {
            writeln!(io::stdout(), "{HELP}")?;
        }
        return Ok(ExitCode::SUCCESS);
    }
    match dispatch(&args) {
        Ok(s) => {
            writeln!(io::stdout(), "{s}")?;
            Ok(ExitCode::SUCCESS)
        }
        Err(s) => {
            eprintln!("{s}");
            Ok(ExitCode::from(2))
        }
    }
}
fn main() -> ExitCode {
    match run() {
        Ok(status) => status,
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
