use luxun_rs::{WORKS, get, lookup, search, select};
use std::collections::HashSet;
use std::fs;
use std::process::Command;

#[test]
fn edition_is_complete() {
    let lengths: Vec<_> = WORKS
        .chunk_by(|a, b| a.volume == b.volume)
        .map(<[_]>::len)
        .collect();
    assert_eq!(
        lengths,
        [
            63, 61, 98, 123, 178, 125, 137, 45, 74, 104, 55, 29, 133, 51, 30, 69, 21, 81,
            24, 26
        ]
    );
    assert_eq!(WORKS.len(), 1527);
    assert_eq!(
        WORKS.iter().map(|w| w.module).collect::<HashSet<_>>().len(),
        62
    );
    assert_eq!(WORKS.iter().filter(|w| w.choice.is_some()).count(), 102);
    for w in WORKS {
        let [hit] = &lookup(w.id)[..] else {
            panic!("编号有误 {}", w.id)
        };
        assert_eq!(hit.id, w.id);
    }
}

#[test]
fn every_program_runs_and_is_unique() {
    let mut outputs = HashSet::new();
    let mut names = HashSet::new();
    for w in WORKS {
        assert_eq!(get(w.volume, w.number).unwrap().id, w.id);
        assert!(names.insert((w.module, w.name)), "{}", w.id);
        for alt in [false, true] {
            if alt && w.choice.is_none() {
                assert_eq!(w.read(false), w.read(true));
                continue;
            }
            let output = w.read(alt);
            assert!(output.chars().count() > 9, "{} {output}", w.id);
            assert_eq!(output, output.trim(), "{}", w.id);
            assert!(!output.contains(['\r', '\0', char::REPLACEMENT_CHARACTER]));
            assert!(
                outputs.insert(output.clone()),
                "重复输出 {} {alt}\n{output}",
                w.id
            );
            assert!(w.program(alt).contains(w.code));
            assert!(w.program(alt).ends_with("}\n"));
        }
    }
}

#[test]
fn sources_and_page_anchors_match() {
    for book in WORKS.chunk_by(|a, b| a.module == b.module) {
        let src = fs::read_to_string(format!("src/books/{}.rs", book[0].module)).unwrap();
        let lines = src.lines().collect::<Vec<_>>();
        for w in book {
            let i = w.line - 1;
            assert_eq!(lines[i], format!("/// {} {}", w.id, w.title));
            let from = i + lines[i..]
                .iter()
                .take_while(|l| l.starts_with("///"))
                .count();
            let code = lines[from..from + w.code.lines().count()].join("\n");
            assert_eq!(code, w.code, "{}", w.id);
            assert!(
                w.scan
                    .ends_with(&format!("{:02}_%281948%29.pdf#page={}", w.volume, w.page)),
                "{}",
                w.id
            );
        }
    }
}

#[test]
fn addresses_and_forms() {
    for title in ["狂人日記", "1.27", "01 27", "《呐喊》 · 狂人日记", "字缝"]
    {
        assert_eq!(lookup(title)[0].id, "1.27");
    }
    assert_eq!(lookup("阿Ｑ正傳")[0].id, "1.35");
    assert_eq!(lookup("纪念刘和珍君")[0].id, "3.48");
    assert_eq!(select("朝華夕拾").len(), 12);
    assert_eq!(select("吶喊").len(), 15);
    assert_eq!(select("偽自由書").len(), 50);
    assert_eq!(select("古小說鈎沈").len(), 36);
    assert_eq!(lookup("示眾")[0].id, "2.35");
    assert_eq!(lookup("這個與那個")[0].id, "3.27");
    assert_eq!(select("藝術論").len(), 13);
    assert_eq!(select("藝術論（盧氏）").len(), 8);
    assert_eq!(select("艺术论（蒲氏）").len(), 5);
    assert_eq!(select("２０").len(), 26);
    assert_eq!(lookup("２０．２６")[0].id, "20.26");
    assert_eq!(
        lookup("鼻子").iter().map(|w| w.id).collect::<Vec<_>>(),
        ["11.51", "16.53"]
    );
    assert_eq!(lookup("现代日本小说集 鼻子")[0].id, "11.51");
    assert_eq!(lookup("譯叢補 鼻子")[0].id, "16.53");
    assert_eq!(lookup("艺术论 小序")[0].id, "15.23");
    assert!(select("1.0").is_empty());
    assert!(select("21").is_empty());
    assert!(select("《》").is_empty());
    assert!(lookup("20.27").is_empty());
    assert!(lookup("01：0").is_empty());
    assert!(lookup("题记").len() > 1);
    assert!(lookup("199.1").is_empty());
    assert!(lookup("0.0").is_empty());
    assert!(lookup("").is_empty());
    assert!(get(usize::MAX, 1).is_none());
    assert!(get(1, 0).is_none());
}

#[test]
fn text_and_code_queries_are_distinct() {
    assert!(search("闰土").iter().any(|(w, _)| w.title == "故乡"));
    assert!(
        search("rust:step_by(2)")
            .iter()
            .any(|(w, line)| w.title == "狂人日记" && line.contains("step_by"))
    );
    assert!(search("rust:STEP_BY(2)").is_empty());
    assert!(search("rust:").is_empty());
    assert!(search("  ").is_empty());
}

#[test]
fn choices_change_the_action() {
    let read = |v, n, alt| get(v, n).unwrap().read(alt);
    let diary = read(1, 27, false);
    assert!(diary.contains("仁义道德") && diary.contains("吃人吃人"));
    assert!(!read(1, 27, true).contains("吃人"));
    assert_eq!(read(1, 41, false).matches("一株枣树").count(), 2);
    assert_eq!(read(1, 41, true).matches("一株枣树").count(), 1);
    assert!(read(1, 34, false).contains("老爷"));
    assert!(read(1, 34, true).contains("迅哥儿"));
    assert!(read(2, 30, false).contains("空手"));
    assert!(read(2, 30, true).contains("一只碗"));
    assert!(read(5, 173, false).starts_with("下雨天，留客天，留我不？留！"));
    assert!(read(5, 173, true).starts_with("下雨天留客，天留，我不留。"));
    assert!(read(7, 3, false).contains("广州的灯"));
    assert!(read(7, 3, true).contains("没有我的信"));
    assert!(read(9, 23, false).contains("只存题目"));
    assert!(read(20, 3, true).contains("过户0名"));
    assert!(read(20, 26, false).contains("第1卷"));
}

fn cli(args: &[&str]) -> (bool, String, String) {
    let run = Command::new(env!("CARGO_BIN_EXE_luxun"))
        .args(args)
        .output()
        .unwrap();
    (
        run.status.success(),
        String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n"),
        String::from_utf8(run.stderr).unwrap(),
    )
}

#[test]
fn exported_code_is_clean() {
    let w = get(1, 27).unwrap();
    let (ok, stdout, stderr) = cli(&["code", "狂人日记", "--alt"]);
    assert!(ok && stderr.is_empty());
    assert_eq!(stdout, w.program(true));
    let (ok, both, _) = cli(&["compare", "1.27"]);
    assert!(ok && both.contains(&w.read(false)) && both.contains(&w.read(true)));
    assert_eq!(cli(&["scan", "1.27"]).1.trim(), w.scan);
}

#[test]
fn errors_go_to_stderr() {
    for args in [
        &["code", "题记"][..],
        &["compare", "药"],
        &["1.999"],
        &["--wrong"],
        &["find"],
        &["药", "--alt"],
    ] {
        let (ok, out, err) = cli(args);
        assert!(!ok && out.is_empty() && !err.is_empty(), "{args:?}");
    }
    assert!(cli(&[]).1.contains("luxun"));
    let (ok, out, err) = cli(&["鼻子"]);
    assert!(!ok && out.is_empty() && err.contains("11.51") && err.contains("16.53"));
}
