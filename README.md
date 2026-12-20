# 鲁迅全集.rs

把二十卷本《鲁迅全集》写成 **1,527 个可以独立运行的中文 Rust 函数**。

[下载全书 ZIP](https://github.com/fttawa/luxun-rs/archive/refs/heads/main.zip) · [离线读本](dist/鲁迅全集.html) · [单文件 Rust 版](dist/鲁迅全集.rs) · [分卷目录与扫描页](data/README.md) · [浏览 62 个模块](src/books)

在[《狂人日记》](src/books/呐喊.rs#L18-L33)里，把灯挪近一点，只需把迭代器的起点往后挪一个字。

```rust
let 旧账 = "仁吃义人道吃德人";
let 隔一个字 = |起点| 旧账.chars().skip(起点).step_by(2).collect::<String>();
let 大字 = 隔一个字(0);
let 小字 = 隔一个字(1);
```

运行 `cargo run --offline --quiet -- 狂人日记`，读到的是这几行。

> 摊在灯下是仁义道德。<br>
> 把灯挪近一寸，字缝里还印着一行。<br>
> 吃人吃人。<br>
> 我小时候，吃过没有？

再加 `--alt`，狂人只照着大字念。

> 合上书，四面都说我好了。<br>
> 我也跟他们念了一遍，仁义道德。

全书有 102 处可以这样**换一笔**。动一个条件，再读一次，看看故事里什么变了，什么还在。

## 从哪里翻开

| 篇目 | 程序里发生的事 |
| --- | --- |
| [1.28　孔乙己](src/books/呐喊.rs#L35-L55) | 掌柜能从 `BTreeMap` 里查到十九个钱。擦掉这笔债以后，谁还记得这个人？ |
| [1.34　故乡](src/books/呐喊.rs#L129-L142) | `mem::replace` 把「迅哥儿」换成「老爷」，旧称呼还握在手里。 |
| [1.41　秋夜](src/books/野草.rs#L1-L15) | 让编者调用一次 `dedup()`。后园空出了一块天。 |
| [2.30　祝福](src/books/彷徨.rs#L1-L11) | 庙祝用 `take()` 拿走了积蓄，四婶却还管着供桌上的碗。 |
| [2.35　示众](src/books/彷徨.rs#L56-L64) | `cycle().skip(1)` 把目光传给下一个人，直到最后一个人盯住第一个人。 |
| [5.173　点句的难](src/books/花边文学.rs#L537-L562) | 不动十个字，只移动标点，客人便要起身找伞。 |
| [6.09　拿来主义](src/books/且介亭杂文.rs#L79-L95) | 用 `match` 分派鱼翅、鸦片、烟枪和烟灯的去处。 |
| [7.03　两地书·第二集](src/books/两地书.rs#L25-L39) | 两条消息通道，一条去广州，另一条等回音。 |
| [9.23　嵇荀录（亡）](src/books/嵇康集.rs#L211-L224) | 目录里有书名，正文那个位置保留 `None`。 |
| [10.53　柳毅传](src/books/唐宋传奇集.rs#L94-L107) | 一封没有实现 `Copy` 的家书，从袖中交给龙宫。 |
| [11.51　鼻子](src/books/现代日本小说集.rs#L79-L97) · [16.53　鼻子](src/books/译丛补.rs#L215-L225) | 芥川的鼻子能变短，果戈理的鼻子还能离开脸，穿官服出门。 |
| [20.03　死魂灵](src/books/死魂灵.rs#L20-L40) | 过户之前，先让名册 `retain` 还活着的人。这笔生意还做得成吗？ |
| [20.25　鲁迅先生的名、号、笔名](src/books/卷末附录.rs#L30-L45) | 四个署名，四张稿费单，四个共享引用指向同一人。 |

## 不装 Rust 也能读

下载 ZIP，解压后双击 [dist/鲁迅全集.html](dist/鲁迅全集.html)。也可以在 GitHub 的文件页面点 **Download raw file**，单独保存这一份 HTML。打开本地文件即可，不需要服务器。

- **目录**按卷、书、篇浏览。按 `/` 搜索全书，试试 `闰土`、`阿Ｑ正傳`、`1.27` 或 `rust:step_by(2)`。按 `←` `→` 翻篇，地址末尾可用 `#1.27` 和 `#1.27-alt` 定位两种写法。
- **选读**有[八条路线](edition/routes.tsv)。可以从《示众》跟着看客走，也可以从《孔乙己》沿着一笔账读到《死魂灵》。书签和阅读偏好只在本机保存，能否跨次保留取决于浏览器设置。
- **换一笔**同步切换文字和 `main()` 的参数。选「全部卷」并勾上「可换一笔」，可以连续读完 102 组。每份输出都在生成读本时由 Rust 实际算出，浏览器只负责展示。复制或保存得到的源码自带 `main()`。
- **原书 PDF** 链接需联网，指向维基共享资源上的整卷扫描文件，部分阅读器会忽略跳页指令。请按页面标出的文件页序定位。

## 跑起来

只需标准库，使用 Rust 2024 edition，在 Rust 1.93.1 上验收。可以只带走 [dist/鲁迅全集.rs](dist/鲁迅全集.rs)，下面两条命令在 PowerShell 中运行。

```powershell
rustc --edition=2024 .\dist\鲁迅全集.rs -o .\luxun.exe
.\luxun.exe compare 秋夜
```

也可以克隆整个项目，在工程根目录执行。

```sh
cargo run --offline --quiet -- list
cargo run --offline --quiet -- list 7
cargo run --offline --quiet -- list 艺术论
cargo run --offline --quiet -- 孔乙己
cargo run --offline --quiet -- pair 1.27
cargo run --offline --quiet -- compare 故乡
cargo run --offline --quiet -- 现代日本小说集 鼻子
cargo run --offline --quiet -- find 闰土
cargo run --offline --quiet -- find rust:take
cargo run --offline --quiet -- all 野草
cargo run --offline --quiet -- scan 20.03
```

在终端运行 `cargo run --offline --quiet` 进入交互阅读。回车向后，`p` 向前，`s` 并读源码与改写，`c` 对照两种写法，`q` 退出。直接输入篇名或编号可以跳转。遇到同名篇目，程序会列出候选编号。

单独导出一篇时，请使用 UTF-8。以下写法适用于 PowerShell 7。

```powershell
cargo run --offline --quiet -- code 故乡 --alt | Set-Content -Encoding utf8 guxiang.rs
rustc --edition=2024 guxiang.rs -o guxiang.exe
.\guxiang.exe
```

## 当作 Rust 库

```rust
use luxun_rs::{books::野草, get, lookup};

let 秋夜 = get(1, 41).unwrap();
assert_eq!(秋夜.read(false), 野草::两株枣树(false));
assert_eq!(秋夜.read(true).matches("一株枣树").count(), 1);
assert_eq!(lookup("鼻子").len(), 2);
println!("{}", 秋夜.program(true));
```

`WORKS` 按卷次排列。`get` 按卷号与卷内序号定位，`lookup` 查标题或函数名，`select` 选一卷或一本，`search` 检索改写、札记和源码。见 [src/lib.rs](src/lib.rs) 和 [src/query.rs](src/query.rs)。

## 这套「全集」的范围

这里沿用 1938 年初编二十卷本的卷次，按 1948 年印本扫描文件编目。前十卷含创作、书信、古籍辑校与文学史，后十卷以译作为主，另收附文和编校资料。

**这是文学改写，原著全文与扫描件均未收入仓库。** 1,527 是项目划分的单元数。一个单元可以是一篇、一章、一幕或一组文字。例如《两地书》按序言和三集合为四个单元。故事取一个动作或意象，评论、书目与辑佚有时借题设一个小实验。对白、数字和情节有虚构与简化，第二种写法还会设想另一种可能。请勿把运行结果当作鲁迅原话、史料或原作引文。

底本、分卷范围、其他作者和译者的说明，以及逐篇出处见[全书总目](data/README.md)。

## 改一篇，再印一遍

1. 在 [src/books](src/books) 找到相应函数。保留上方的编号与篇名。普通篇目无参数，可换一笔的函数接受一个 `bool`，`false` 是默认读法。札记与两种标签写在函数上方的 `///` 注释中。
2. 只用标准库，函数返回 `String`。让每个函数能单独拿到一页空纸上编译。标题或页码有改动时，同步更新 [data/contents.tsv](data/contents.tsv)。
3. 运行以下命令重新生成出版物并检查。`dist` 和 `data/volumes` 由 [publish.rs](examples/publish.rs) 写出，请在源文件中修改。

```sh
cargo fmt --all
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline --all-targets
cargo test --locked --offline --doc
cargo run --locked --offline --example publish
cargo run --locked --offline --example publish -- --check
cargo test --locked --offline --test standalone -- --ignored --nocapture
```

最后一项耗时较长。它把 1,527 个默认程序和 102 个分支分别交给 `rustc`，运行每个独立的可执行文件，再逐字比较输出。
