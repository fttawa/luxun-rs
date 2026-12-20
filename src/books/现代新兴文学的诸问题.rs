/// 17.06 小引
pub fn 新兴二字() -> String {
    let mut 篇名 = String::from("文学的诸问题");
    篇名.insert_str(0, "新兴");
    format!("给「{篇名}」添个年代。问题倘真会自己长大，书里的答案明年就得再量一遍。")
}

/// 17.07 现代新兴文学的诸问题
pub fn 十四道问题() -> String {
    let 问题 = 1..=14;
    let 格子 = 问题
        .map(|序| if 序 == 14 { "？" } else { "·" })
        .collect::<String>();
    format!("{格子}\n十四节排完，车间门口新贴一首诗，替编者又添了一问。")
}
