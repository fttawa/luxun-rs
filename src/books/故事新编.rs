/// 2.53 序言
pub fn 油滑() -> String {
    let mut 神话 = vec!["远古", "英雄"];
    神话.insert(1, "刚才在街口遇到的人");
    format!(
        "{}。\n排字工问中间一句是不是串了行。我叫他就这么印。",
        神话.join("，")
    )
}

/// 2.54 补天
pub fn 天上的窟窿() -> String {
    let mut 天 = vec!["青", "裂口", "青", "裂口"];
    for 缝 in &mut 天 {
        if *缝 == "裂口" {
            *缝 = "五色石";
        }
    }
    format!(
        "{}。天缝好了。\n女娲躺下，刚能站稳脚的小人就来量她身上哪一块地方适宜扎营。",
        天.join("·")
    )
}

/// 2.55 奔月
pub fn 晚饭() -> String {
    let 日历 = ["乌鸦炸酱面"; 7];
    let 花样 = 日历.into_iter().collect::<std::collections::BTreeSet<_>>();
    let 菜单 = 花样.into_iter().collect::<Vec<_>>().join("、");
    format!(
        "羿射下来那么多太阳，七天的菜单却只须写一行。\n{菜单}。\n月亮升起来了。地上少摆了一双筷子。"
    )
}

/// 2.56 理水
pub fn 治水() -> String {
    let mut 文件 = vec!["调查", "视察", "开会"];
    let mut 水路 = String::from("山山山");
    水路.replace_range("山".len().."山山".len(), "川");
    文件.push("讨论禹的办法");
    format!(
        "案上已有{}件公文。\n案下的禹一身泥，摊开手掌，{}。水倒先走了。",
        文件.len(),
        水路
    )
}

/// 2.57 采薇
pub fn 不食周粟() -> String {
    let 食物 = [("粟", "周"), ("薇", "周")];
    let 饭 = 食物.iter().filter(|(_, 国)| *国 != "周").count();
    format!("有人替首阳山的野菜也上了户口。\n伯夷叔齐的菜单一下子只剩{饭}行。")
}

/// 2.58 铸剑
/// 换一笔 | 合葬 | 认得出三个人
pub fn 鼎里的头(留下姓名: bool) -> String {
    let mut 鼎 = ["眉间尺", "黑衣人", "王"];
    鼎.rotate_right(1);
    if !留下姓名 {
        鼎.fill("人");
    }
    let 王位 = 鼎.iter().position(|&头| 头 == "王");
    format!(
        "鼎里浮起三颗头，{}。\n{}",
        鼎.join("、"),
        王位.map_or("大臣们只好向整口鼎跪下。".to_owned(), |位| format!(
            "第{}颗还可以独享葬礼。",
            位 + 1
        ))
    )
}

/// 2.59 出关
pub fn 过关费() -> String {
    let mut 话 = String::new();
    while 话.chars().count() < 5000 {
        话.push_str("不可说尽");
    }
    format!(
        "老子想过关，关吏先收下{}字的讲稿。\n青牛没写一个字，也出去了。",
        话.chars().count()
    )
}

/// 2.60 非攻
pub fn 解带为城() -> String {
    let mut 攻 = vec!["云梯"; 9];
    let mut 守 = 10;
    while 攻.pop().is_some() {
        守 -= 1;
    }
    format!(
        "公输般把办法用尽，墨子手里还剩{守}着。宋国保住了。\n回程下雨，宋国的守门人没让他进门。"
    )
}

/// 2.61 起死
pub fn 复活的条件() -> String {
    let 白骨 = Some("活人");
    let 衣服: Option<&str> = None;
    let 齐全 = 白骨.zip(衣服);
    format!(
        "庄子办妥了生死。衣裳呢？{}。\n复活的人一把揪住他的袍子，先议眼前的事。",
        齐全.map_or("法术里没有这一项", |(_, 衣)| 衣)
    )
}
