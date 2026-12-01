//! Every string the game shows, in Simplified Chinese and English. `{}`
//! style placeholders such as `{n}` are filled with [`fill`].

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

impl Lang {
    /// English when `GIZLET_LANG` starts with `en`, Chinese otherwise.
    pub fn from_env() -> Lang {
        match std::env::var("GIZLET_LANG") {
            Ok(v) if v.starts_with("en") => Lang::En,
            _ => Lang::Zh,
        }
    }
}

macro_rules! strings {
    ($($name:ident => ($zh:expr, $en:expr),)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum T { $($name,)* }

        pub const ALL: &[T] = &[$(T::$name,)*];

        pub fn tr(lang: Lang, t: T) -> &'static str {
            match t {
                $(T::$name => match lang { Lang::Zh => $zh, Lang::En => $en },)*
            }
        }
    };
}

strings! {
    AppName => ("数学谜题屋", "Math Puzzle House"),
    Tagline => ("从发现规律到攻克难题", "Discover a pattern. Take on a challenge."),
    RulerName => ("消失的刻度", "The Missing Marks"),
    RulerBlurb => ("用缺了刻度的尺子，量出毛毛虫有多长", "Measure caterpillars with a ruler full of gaps"),
    PolyName => ("方砖朋友图鉴", "Square Friends"),
    PolyBlurb => ("手拉手的方砖，能排出几种样子？", "How many shapes can hand-holding squares make?"),
    TierPlay => ("探索", "Explore"),
    TierStudio => ("进阶", "Advanced"),
    TierExpert => ("专家", "Expert"),
    TileName => ("拼板研究室", "Tiling Lab"),
    TileBlurb => ("五格骨牌铺板与三色挑战", "Pentomino tiling and the three-color challenge"),
    TileGuide => ("5×12 接力铺板", "5×12 Assisted Tiling"),
    TileGuideRules => ("四块骨牌已固定。用其余八块填满 5×12 棋盘。", "Four pieces are fixed. Fill the 5×12 board with the eight remaining pentominoes."),
    TileGuideWin => ("加上四块固定骨牌，十二块五格骨牌恰好盖满 60 格。", "The twelve pentominoes cover all 60 cells, including the four fixed pieces."),
    TileFull => ("6×10 五格骨牌", "6×10 Pentominoes"),
    TileFullRules => ("旋转或翻转十二块不同的五格骨牌，填满 6×10 棋盘。", "Rotate or flip the twelve distinct pentominoes to fill the entire 6×10 board."),
    TileFullWin => ("十二块五格骨牌铺满了 6×10 棋盘。", "You tiled the 6×10 board with all twelve pentominoes."),
    TileColor => ("三色拼板", "Three-Color Tiling"),
    TileColorRules => ("用十五块拼片填满 6×10 棋盘。同色拼片可以碰角，不能共边。", "Fill the 6×10 board with fifteen pieces. Pieces of the same color may meet at a corner but cannot share an edge."),
    TileColorWin => ("棋盘已铺满，所有同色拼片均未共边。", "The board is filled and no pieces of the same color share an edge."),
    TileTray => ("拼片", "Pieces"),
    TilePick => ("从拼片栏选一块拿起", "Choose a piece from the tray"),
    TileTake => ("拿起", "Take"),
    TilePlace => ("放下", "Place"),
    TileMove => ("移动", "Move"),
    TileRotate => ("旋转", "Rotate"),
    TileFlip => ("翻转", "Flip"),
    TileCancel => ("取消", "Cancel"),
    TileSwitch => ("切换区域", "Switch area"),
    TileReturn => ("收回", "Return"),
    TileLift => ("选中棋盘上的拼片可重新摆放", "Select a piece on the board to move it"),
    TileLiftShort => ("提起", "Lift"),
    TileReady => ("可以放下", "Fits here"),
    TileOutside => ("拼片超出棋盘", "Outside the board"),
    TileOverlap => ("拼片重叠", "Pieces overlap"),
    TileNeighbor => ("同色拼片不能共边", "Same-color pieces share an edge"),
    TileFixed => ("这块是固定的", "This piece is fixed"),
    TilePlaced => ("这块已在棋盘上", "This piece is already on the board"),
    TileEmpty => ("这个位置没有拼片", "No piece at this position"),
    TileSourceName => ("五格骨牌铺板", "Pentomino Tiling"),
    TileSourceIdea => ("MathPuzzle 的多格形专页汇总了十二种五格骨牌及其拼铺问题。这里设计了 5×12 接力铺板与 6×10 完整铺板。", "MathPuzzle's Polyforms page covers the twelve pentominoes and links to tiling puzzles. This game includes an assisted 5×12 board and a full 6×10 board."),
    ColorSourceBy => ("Ed Pegg Jr. 与 Patrick Hamlyn，MathPuzzle 三色拼板", "Ed Pegg Jr. with assistance from Patrick Hamlyn, MathPuzzle's three-color puzzle"),
    ColorSourceIdea => ("灵感来自 MathPuzzle 的十五片三色拼板。这里使用重新设计的拼片和棋盘，同样要求同色拼片不能共边。", "Inspired by the fifteen-piece three-color puzzle on MathPuzzle. We designed a new set of pieces and a board around the same edge rule."),
    RulerCoverage => ("可量长度", "Lengths covered"),
    ChallengeComplete => ("挑战完成", "Challenge complete"),
    Stars => ("{a}/{b}", "{a}/{b}"),

    HintOpen => ("进入", "Open"),
    HintSource => ("题目从哪来", "Where it's from"),
    HintBack => ("返回", "Back"),
    HintQuit => ("退出", "Quit"),
    HintPlay => ("开始", "Play"),
    HintMenu => ("菜单", "Menu"),
    HintHint => ("提示", "Hint"),
    HintMeasure => ("量一量", "Measure"),
    HintMark => ("画/擦刻度", "Draw/erase"),
    HintSquare => ("放/拿方砖", "Add/remove"),
    HintNext => ("继续", "Next"),
    HintClose => ("关闭", "Close"),
    HintChoose => ("选择", "Choose"),
    HintClear => ("清空", "Clear"),

    ChooseLevel => ("选一关吧", "Choose a level"),
    Done => ("完成", "Done"),

    R1Name => ("毛毛虫量身高", "Caterpillar Check-up"),
    R1Desc => ("尺子上只剩 0、1、4、6 四道刻度。毛毛虫们排着队，都想知道自己有多长。", "Only the marks 0, 1, 4 and 6 are left on this ruler. The caterpillars are queuing up to find out how long they are."),
    R2Name => ("九厘米的尺子", "The 9 cm Ruler"),
    R2Desc => ("这把尺子长 9 厘米，只剩 5 道刻度。3、4、5、7、8 都去哪儿了？还能量出来吗？", "This 9 cm ruler has only 5 marks. Where did 3, 4, 5, 7 and 8 go? Can you still measure them?"),
    R3Name => ("自己做尺子", "Make Your Own Ruler"),
    R4Name => ("再长一点", "A Little Longer"),
    R5Name => ("十三厘米挑战", "The 13 cm Challenge"),
    R6Name => ("十七厘米大挑战", "The 17 cm Big Challenge"),
    R7Name => ("大师尺", "The Master Ruler"),
    DesignDesc => ("尺子长 {len} 厘米，一共只能有 {m} 道刻度，两头已经画好了。让 1 到 {len} 的每个长度都量得出来！", "The ruler is {len} cm long and may have only {m} marks; both ends are already drawn. Make every length from 1 to {len} measurable!"),

    MeasureGoal => ("这只毛毛虫长 {n} 厘米。把它挪到两道刻度中间，量一量！", "This caterpillar is {n} cm long. Slide it between two marks to measure it!"),
    Aligned => ("对准啦！", "Lined up!"),
    NotAligned => ("两头都要对准刻度哦", "Both ends must touch a mark"),
    Measured => ("量好啦！", "Measured!"),
    MeasureWin => ("这把尺子只有 {m} 道刻度，却能量出 1 到 {len} 的每一个长度！", "Only {m} marks, yet this ruler measures every length from 1 to {len}!"),
    MarksLeft => ("还能画 {k} 道刻度", "{k} marks left to draw"),
    NoMarksLeft => ("刻度用完啦，擦掉一道再试试", "No marks left: erase one and try again"),
    Missing => ("还量不出：{list}", "Not yet: {list}"),
    DesignWin => ("你做出了一把稀疏尺！{m} 道刻度就量出了 1 到 {len} 的全部长度。", "You made a sparse ruler! {m} marks measure every length from 1 to {len}."),
    HintHere => ("试试在这里画一道", "Try a mark here"),
    HintErase => ("这一道先擦掉试试", "Try erasing this one"),
    Cm => ("厘米", "cm"),

    P1Name => ("三块方砖", "Three Squares"),
    P2Name => ("四块方砖", "Four Squares"),
    P3Name => ("五块方砖", "Five Squares"),
    PolyDesc => ("{n} 块方砖边挨着边手拉手，能排出几种不一样的形状？转一转、翻一翻就一样的，只算一种。", "{n} squares hold hands edge to edge. How many different shapes can they make? Shapes that match after a turn or a flip count once."),
    PolyGoal => ("放 {n} 块方砖，让它们边挨着边", "Place {n} squares touching edge to edge"),
    PolyNew => ("新朋友！收进图鉴", "A new friend for the album!"),
    PolyDup => ("图鉴里有它啦！转一转、翻一翻就一样", "Already in the album: turn or flip it and they match"),
    PolyApart => ("方砖要边挨着边，手拉手才行", "Squares must touch edge to edge"),
    PolyHint => ("图鉴里亮起的影子，就是还没找到的朋友", "The shadow in the album is a friend still to find"),
    Album => ("图鉴", "Album"),
    PolyWin3 => ("三块方砖只有 2 种形状：一条直线，一个拐角。", "Three squares make just 2 shapes: a line and a corner."),
    PolyWin4 => ("四块方砖一共有 5 种形状。很多拼图游戏里的方块，就是这 5 位朋友！", "Four squares make 5 shapes. Plenty of puzzle games are built from these five friends!"),
    PolyWin5 => ("五块方砖有 12 种形状，叫五格骨牌。它们能拼满 6×10 的长方形，拼法有 2339 种！", "Five squares make 12 shapes, the pentominoes. Together they fill a 6×10 rectangle in 2,339 ways!"),

    Brilliant => ("太棒啦！", "Brilliant!"),
    Paused => ("休息一下", "Paused"),
    KeepPlaying => ("继续玩", "Keep playing"),
    VoiceGuide => ("播放语音引导", "Play voice guide"),
    StartOver => ("重新开始", "Start over"),
    BackToLevels => ("回到选关", "Back to levels"),

    SourceTitle => ("这道题从哪来", "Where this puzzle comes from"),
    RulerSourceName => ("稀疏尺 Sparse Rulers", "Sparse Rulers"),
    RulerSourceBy => ("Ed Pegg Jr.《Math Games: Rulers, Arrays, and Gracefulness》，2004 年，MathPuzzle.com", "Ed Pegg Jr., “Math Games: Rulers, Arrays, and Gracefulness”, 2004, MathPuzzle.com"),
    RulerSourceIdea => ("文章讲到：刻度 0、1、4、6 的尺子能量出 1 到 6 的每个长度，这就是第一关的尺子；还讲了用最少的刻度量出所有长度的稀疏尺。我们把它变成了量毛毛虫，再请你自己设计最省刻度的尺子。", "The column shows that marks at 0, 1, 4 and 6 measure every length from 1 to 6, the ruler in our first level, and discusses sparse rulers that measure everything with few marks. We turned it into measuring caterpillars, then designing your own thrifty ruler."),
    PolySourceName => ("多格骨牌 Polyominoes", "Polyominoes"),
    PolySourceBy => ("MathPuzzle.com 的 Polyforms 专页，Ed Pegg Jr. 整理", "The Polyforms page on MathPuzzle.com, by Ed Pegg Jr."),
    PolySourceIdea => ("灵感来自多格骨牌：把 n 个正方形边对边拼在一起，一共有多少种形状？这是 MathPuzzle 多格形专页围绕的经典问题。我们把方块变成手拉手的朋友，让你自己发现：转一转、翻一翻就一样的，只算一种。", "Inspired by polyominoes: how many shapes can n squares joined edge to edge make? It is the classic question behind MathPuzzle's Polyforms page. We turned the squares into friends holding hands, so you can find out for yourself that turned or flipped shapes count once."),
    SourceScan => ("扫码看原题", "Scan for the original"),
    SourceCredit => ("题目创意属于原作者。游戏的代码、画面和文字是我们原创的，以 MIT 许可开源。", "The puzzle ideas belong to their authors. Our code, art and text are original and open source under the MIT license."),
}

/// Replaces each `{key}` in `template` with its value.
pub fn fill(template: &str, pairs: &[(&str, String)]) -> String {
    let mut out = template.to_string();
    for (key, value) in pairs {
        out = out.replace(&format!("{{{key}}}"), value);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_string_is_translated_and_placeholders_match() {
        for &t in ALL {
            let (zh, en) = (tr(Lang::Zh, t), tr(Lang::En, t));
            assert!(!zh.is_empty() && !en.is_empty(), "{t:?}");
            let keys = |s: &str| {
                let mut k: Vec<String> =
                    s.split('{').skip(1).filter_map(|p| p.split_once('}').map(|(k, _)| k.to_string())).collect();
                k.sort();
                k.dedup();
                k
            };
            assert_eq!(keys(zh), keys(en), "{t:?}");
        }
    }

    #[test]
    fn fill_replaces_every_occurrence() {
        let s = fill(tr(Lang::En, T::DesignDesc), &[("len", "6".into()), ("m", "4".into())]);
        assert!(s.contains("6 cm long and may have only 4 marks"));
        assert!(s.contains("from 1 to 6"));
        assert!(!s.contains('{'));
    }
}
