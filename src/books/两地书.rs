/// 7.01 序言
pub fn 拆开两束信() -> String {
    let 甲 = [(1, "提笔"), (3, "再答")];
    let 乙 = [(2, "回信"), (4, "追问")];
    let mut 合订 = [甲, 乙].concat();
    合订.sort_by_key(|信| 信.0);
    let 对话 = 合订.iter().map(|信| 信.1).collect::<Vec<_>>();
    format!(
        "两只抽屉里的纸，照日子一穿。{}。\n原来沉默的日子也有次序。",
        对话.join("，")
    )
}

/// 7.02 第一集 北京（1925年3月至7月）
/// 两地书的对白都是拟写。通道两端在同一线程，先寄后收。
pub fn 同城() -> String {
    let (投进, 取出) = std::sync::mpsc::channel();
    投进.send("先生，您有一点工夫么？").unwrap();
    let 信 = 取出.recv().unwrap();
    format!(
        "北京，三月。\n「{信}」\n两个人住在同一个城里。这张纸先试着走完师生之间的几步路。"
    )
}

/// 7.03 第二集 厦门与广州（1926年9月至1927年1月）
/// 第二条通道留给回信。try_recv 暂时读不到，不表示对方已经关上信箱。
/// 换一笔 | 等到回信 | 误了一班船
pub fn 海上的信(迟一班: bool) -> String {
    use std::sync::mpsc;
    let (厦门, 广州) = mpsc::channel();
    let (寄回, 等信) = mpsc::channel();
    厦门.send("厦门今夜有风。").unwrap();
    let 收到 = 广州.recv().unwrap();
    if !迟一班 {
        寄回.send("广州的灯还亮着。").unwrap();
    }
    let 答 = 等信.try_recv().unwrap_or("轮船到了。这回没有我的信。");
    format!("一九二六年秋。\n去信。{收到}\n回音。{答}")
}

/// 7.04 第三集 北平与上海（1929年5月至6月）
pub fn 北平的邮戳() -> String {
    let mut 信封 = ["北平", "上海"];
    let 去程 = 信封.join(" → ");
    信封.reverse();
    format!(
        "{去程}，把旅馆里一日的琐事折成四折。\n{}，把家里的声响带回去。\n两枚邮戳，替同住的人分开了一阵。",
        信封.join(" → ")
    )
}
