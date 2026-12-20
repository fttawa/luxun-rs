/// 1.26 自序
/// 只改醒着的人数。屋子能不能破，函数没有替将来作答。
/// 换一笔 | 喊一声 | 不惊醒他们
pub fn 铁屋(沉默: bool) -> String {
    let mut 屋里 = [false; 5];
    if !沉默 {
        屋里[..2].fill(true);
    }
    let 醒着 = 屋里.into_iter().filter(|人| *人).count();
    match 醒着 {
        0 => "铁壁没有门。最后一盏灯也无人去吹。".into(),
        n => {
            format!("有{n}个人醒了。\n我说这铁屋子断不会破。他们已经在敲墙，一寸一寸地听。")
        }
    }
}

/// 1.27 狂人日记
/// 把两行字交错排进同一行。按字符隔字读，换个起点便换了一部历史。
/// 换一笔 | 读字缝 | 照着大字念
pub fn 字缝(只读大字: bool) -> String {
    let 旧账 = "仁吃义人道吃德人";
    let 隔一个字 = |起点| 旧账.chars().skip(起点).step_by(2).collect::<String>();
    let 大字 = 隔一个字(0);
    let 小字 = 隔一个字(1);
    if 只读大字 {
        format!("合上书，四面都说我好了。\n我也跟他们念了一遍，{大字}。")
    } else {
        format!(
            "摊在灯下是{大字}。\n把灯挪近一寸，字缝里还印着一行。\n{小字}。\n我小时候，吃过没有？"
        )
    }
}

/// 1.28 孔乙己
/// 粉板上能查出债，查不出生死。删去键以后，两次查账都只得到 None。
/// 换一笔 | 掌柜记账 | 伙计记人
pub fn 粉板(记人: bool) -> String {
    let mut 粉板 = std::collections::BTreeMap::from([("孔乙己", "十九")]);
    let mut 年底 = String::new();
    for 节气 in ["年关", "端午", "中秋", "又到年关"] {
        if let Some(钱) = 粉板.get("孔乙己") {
            年底.push_str(&format!("{节气}。孔乙己还欠{钱}个钱。\n"));
        }
        if 节气 == "端午" {
            粉板.remove("孔乙己");
        }
    }
    if 记人 {
        年底.push_str("我拿粉笔添了一行。他用指甲蘸着酒，曾教我写字。");
    } else {
        年底.push_str("下回擦粉板，已经没什么可擦的了。");
    }
    年底
}

/// 1.29 药
pub fn 两条路() -> String {
    let mut 坟场 = std::collections::BTreeMap::new();
    for (路, 姓, 东西) in [("左", "夏", "一圈花"), ("右", "华", "一碟饭")] {
        坟场.insert(路, (姓, 东西));
    }
    let 两边 = 坟场
        .values()
        .map(|(姓, 物)| format!("{姓}家坟前，{物}。"))
        .collect::<Vec<_>>();
    format!(
        "{}\n一条路窄得只够走一个人。两个母亲走到它的中间来了。",
        两边.join("\n")
    )
}

/// 1.30 明天
pub fn 单四嫂子() -> String {
    let 摇篮 = Some("宝儿");
    let mut 屋里 = 摇篮;
    let 人们带走的 = 屋里.take().unwrap();
    let 夜里 = 屋里
        .map(|谁| format!("{谁}在叫她"))
        .unwrap_or_else(|| "再没有咳嗽声催她起床".into());
    format!("早上人们来帮忙，把{人们带走的}抬走了。\n{夜里}。她还是醒着，等明天。")
}

/// 1.31 一件小事
/// 换一笔 | 车夫停下来 | 照乘客的意思走
pub fn 车钱(赶路: bool) -> String {
    let mut 路程 = vec!["北风", "路口"];
    let mut 钱 = Some("一把铜元");
    if 赶路 {
        路程.push("目的地");
    } else {
        路程.push("巡警分驻所");
        钱.take();
    }
    let 回头看 = if 钱.is_some() {
        "没有迟到。那件破棉袄在风里打了几个滚。"
    } else {
        "我把手伸回衣袋。它忽然大得很，叫我无处安放。"
    };
    format!("{}。\n{回头看}", 路程.join("，"))
}

/// 1.32 头发的故事
pub fn 辫子() -> String {
    let mut 后脑勺 = String::from("脑袋辫子");
    let 留在海外 = 后脑勺.split_off("脑袋".len());
    format!(
        "剪下的{留在海外}留在海那边。\n我的{后脑勺}带回来了。一路上，迎面的人只管拿眼睛绕到我背后去。"
    )
}

/// 1.33 风波
pub fn 秤盘里的风波() -> String {
    let 风声 = [
        "皇帝坐了龙庭",
        "七斤没有辫子",
        "赵七爷又穿回长衫",
        "皇帝不坐龙庭了",
    ];
    let 缺的 = 风声.iter().position(|话| 话.contains("没有")).unwrap();
    format!(
        "昨晚，{}，{}，要他的命。\n今天，{}。七斤照旧上船，他头上并没多出什么。",
        风声[0],
        风声[缺的],
        风声.last().unwrap()
    )
}

/// 1.34 故乡
/// replace 交出旧称呼。换一笔时，把它交还给闰土。
/// 换一笔 | 隔着规矩 | 叫回儿时的名字
pub fn 称呼(越过规矩: bool) -> String {
    let mut 称呼 = String::from("迅哥儿");
    let 少年 = std::mem::replace(&mut 称呼, "老爷".into());
    let 开口 = if 越过规矩 { 少年 } else { 称呼 };
    let 末句 = if 开口 == "老爷" {
        "隔在我们中间的那堵墙，这才算砌完。"
    } else {
        "我们挨着坐下。水生和宏儿早到外边去了。"
    };
    format!("闰土动了动嘴唇。\n「{开口}！」\n{末句}")
}

/// 1.35 阿Q正传
/// 换一笔 | 改一改主语 | 留下原账
pub fn 精神胜利法(不改账: bool) -> String {
    let mut 账簿 = Vec::new();
    for (遭遇, 对手) in [
        ("挨了赵太爷一掌", "赵太爷"),
        ("被揪住辫子", "闲人"),
        ("自己打自己", "谁也没"),
    ] {
        let 胜者 = if 不改账 { 对手 } else { "老子" };
        账簿.push(format!("{遭遇}。{胜者}赢了。"));
    }
    format!(
        "{}\n画押那天，圆圈差一点点合拢。管账的手从此空了。",
        账簿.join("\n")
    )
}

/// 1.36 端午节
pub fn 方玄绰() -> String {
    let 月薪: Option<u32> = None;
    let 欠账 = ["煤铺", "裁缝", "学堂"];
    match 月薪.zip(欠账.first()) {
        Some((钱, 谁)) => format!("给{谁}{钱}元。"),
        None => format!(
            "方先生把讨钱的帖子按大小排好。{}家。\n别人的薪水欠着，同自己的薪水欠着，这时候才略有些不同。",
            欠账.len()
        ),
    }
}

/// 1.37 白光
pub fn 榜外() -> String {
    let 名字 = "陈士成";
    let 榜 = ["陈士明", "程士成", "陈仕成"];
    let 名次 = 榜.iter().position(|&人| 人 == 名字);
    match 名次 {
        Some(n) => format!("第{}名。", n + 1),
        None => format!(
            "{}三个字，拆开来都有。合起来看，纸上只剩一片白。\n白光出了城，一直走进水里。",
            名字
        ),
    }
}

/// 1.38 兔和猫
pub fn 兔窝() -> String {
    let mut 窝 = vec!["白的", "黑的"];
    let 第一窝 = std::mem::take(&mut 窝);
    窝.push("才睁眼的");
    format!(
        "先前的{}都不见了。\n墙头一声猫叫，三个孩子忙弯下腰，拿身子护住{}。",
        第一窝.join("、"),
        窝[0]
    )
}

/// 1.39 鸭的喜剧
pub fn 夏夜合唱() -> String {
    let mut 池里 = vec!["蝌蚪"; 8];
    for _ in 0..4 {
        池里.truncate(池里.len().saturating_sub(2));
    }
    let 夏夜 = 池里.first().map(|_| "蛙声").unwrap_or("鸭叫");
    format!("爱罗先珂等了一春。小鸭子长得很快，到了夏天，院子里果然有了{夏夜}。")
}

/// 1.40 社戏
/// 味道是个切片。剔除相同的配料，余下的全不能称斤。
/// 换一笔 | 在船上吃 | 隔天再煮
pub fn 六一公公的豆(重煮: bool) -> String {
    let 锅里 = ["罗汉豆", "盐", "水"];
    let mut 味道 = 锅里.to_vec();
    if !重煮 {
        味道.extend(["月光", "偷来的柴火", "双喜催船的声音"]);
    }
    let 回味 = 味道.strip_prefix(&锅里).unwrap();
    if 回味.is_empty() {
        "豆是那家的豆，煮得也烂。我嚼了很久，少的几样东西，六一公公不曾带来。".into()
    } else {
        format!(
            "掀开锅盖，除了豆，还有{}。\n那一夜的戏台已经很远了。",
            回味.join("、")
        )
    }
}
