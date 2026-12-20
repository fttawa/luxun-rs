use crate::{WORKS, Work, get};
use std::collections::HashMap;
use std::sync::LazyLock;

/// 篇名检索用的有限字形表。正文和代码始终保留原字。
pub const VARIANTS: &str = include_str!("../data/variants.txt");
static FOLD: LazyLock<HashMap<char, char>> = LazyLock::new(|| {
    let mut chars = VARIANTS.trim().chars();
    let mut map = HashMap::new();
    while let Some(c) = chars.next() {
        map.insert(c, chars.next().expect("字形须成对出现"));
    }
    map
});

/// 只用于标题、书名、函数名的近似匹配。
pub fn key(text: &str) -> String {
    text.chars()
        .filter_map(|c| {
            let c = match c {
                '！'..='～' => char::from_u32(c as u32 - 0xfee0)?,
                c => *FOLD.get(&c).unwrap_or(&c),
            };
            c.is_alphanumeric().then(|| c.to_ascii_lowercase())
        })
        .collect::<String>()
        .replace("纪念刘和珍", "记念刘和珍")
        .replace("为了忘却的纪念", "为了忘却的记念")
        .replace("朝华夕拾", "朝花夕拾")
        .replace("古小说钩沈", "古小说钩沉")
}

fn address(query: &str) -> Option<(usize, usize)> {
    let ascii: String = query
        .chars()
        .map(|c| match c {
            '０'..='９' => char::from_u32(c as u32 - 0xfee0).unwrap(),
            _ => c,
        })
        .collect();
    let (a, b) = ascii.split_once(['.', '．', ':', '：', ' ', '　'])?;
    Some((a.parse().ok()?, b.trim().parse().ok()?))
}

fn base(text: &str) -> String {
    key(text.split('（').next().unwrap())
}

/// 返回编号、篇名或函数名匹配的所有候选。可以在篇名前加书名消歧。
pub fn lookup(query: &str) -> Vec<&'static Work> {
    let query = query.trim();
    if let Some((v, n)) = address(query) {
        return get(v, n).into_iter().collect();
    }
    let q = key(query);
    if q.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    let mut best = 0;
    for w in WORKS {
        let title = key(w.title);
        let name = key(w.name);
        let book = key(w.book);
        let scoped = q
            .strip_prefix(&book)
            .or_else(|| q.strip_prefix(&base(w.book)))
            .filter(|s| !s.is_empty());
        let base = base(w.title);
        let rank = if title == q || scoped == Some(&title) {
            5
        } else if base == q || scoped == Some(&base) {
            4
        } else if name == q || scoped == Some(&name) {
            3
        } else if title.contains(&q) || scoped.is_some_and(|part| title.contains(part)) {
            2
        } else if name.contains(&q) {
            1
        } else {
            continue;
        };
        if rank > best {
            hits.clear();
            best = rank;
        }
        if rank == best {
            hits.push(w);
        }
    }
    hits
}

/// 按卷号或书名选目录。「艺术论」包括两个译本。空字符串表示全部。
pub fn select(scope: &str) -> Vec<&'static Work> {
    let scope = scope.trim();
    let text = key(scope);
    let volume = text.parse::<usize>().ok().filter(|_| {
        scope
            .chars()
            .all(|c| c.is_ascii_digit() || ('０'..='９').contains(&c))
    });
    WORKS
        .iter()
        .filter(|w| {
            scope.is_empty()
                || Some(w.volume) == volume
                || key(w.book) == text
                || base(w.book) == text
        })
        .collect()
}

/// 在题名、两种运行结果和编写札记中搜索。`rust:` 按字面检索源码。
pub fn search(query: &str) -> Vec<(&'static Work, String)> {
    let query = query.trim();
    let source = query.strip_prefix("rust:");
    let needle = source.unwrap_or(query).trim();
    if needle.is_empty() {
        return Vec::new();
    }
    let folded = key(needle);
    WORKS
        .iter()
        .filter_map(|w| {
            if source.is_some() {
                return w
                    .code
                    .lines()
                    .enumerate()
                    .find(|(_, s)| s.contains(needle))
                    .map(|(i, s)| (w, format!("L{}  {}", i + 1, s.trim())));
            }
            let mut reading = w.read(false);
            if w.choice.is_some() {
                reading.push('\n');
                reading.push_str(&w.read(true));
            }
            if let Some(line) = reading
                .lines()
                .chain(w.note.lines())
                .find(|s| s.contains(needle))
            {
                return Some((w, line.to_owned()));
            }
            let header = format!("{} {} {} {}", w.id, w.book, w.title, w.name);
            (header.contains(needle)
                || (!folded.is_empty()
                    && [w.book, w.title, w.name]
                        .iter()
                        .any(|s| key(s).contains(&folded))))
            .then(|| (w, reading.lines().next().unwrap_or_default().to_owned()))
        })
        .collect()
}
