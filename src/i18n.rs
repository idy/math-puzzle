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
    TileBox => ("3×5 小盒子", "3×5 Little Box"),
    TileBoxRules => ("把三块骨牌转一转，拼满 3×5 小盒子。", "Turn the three pentominoes to fill the 3×5 box."),
    TileBoxWin => ("三块骨牌正好装满 15 格。", "Three pentominoes fill all 15 cells."),
    TileFour => ("4×5 四块", "Four in a 4×5"),
    TileFourRules => ("用四块骨牌拼满 4×5 棋盘。R 键能把骨牌翻个面。", "Fill the 4×5 board with four pentominoes. R flips a piece over."),
    TileFourWin => ("这四块只有这一种拼法。", "This is the only way these four fit."),
    TileHalf => ("5×6 半套", "5×6 Half Set"),
    TileHalfRules => ("十二块骨牌里的六块，拼满 5×6 棋盘。", "Six of the twelve pentominoes fill the 5×6 board."),
    TileHalfWin => ("这六块是全套的一半。另一半能不能也拼成 5×6？第 7 关见。", "These six are half the set. Can the other half make a 5×6 too? See level 7."),
    TileHole => ("8×8 中空棋盘", "8×8 with a Hole"),
    TileHoleRules => ("中间四格空着。用十二块骨牌铺满其余 60 格。", "The middle four cells stay empty. Cover the other 60 with all twelve pentominoes."),
    TileHoleWin => ("1958 年 Dana Scott 用计算机数过：这个棋盘一共 65 种铺法。", "In 1958 Dana Scott had a computer count them: this board has 65 tilings."),
    TileTwo => ("两个 5×6", "Two 5×6 Boxes"),
    TileTwoRules => ("把十二块骨牌分成两组，左右两个 5×6 各拼满。", "Split the twelve pentominoes into two groups and fill both 5×6 boxes."),
    TileTwoWin => ("分法只有一种，铺法也只有两种。", "There is only one way to split them, and only two tilings."),
    CoinsName => ("天平侦探", "Balance Detective"),
    CoinsBlurb => ("用没有砝码的天平揪出假币", "Catch the fake coin with a balance and no weights"),
    Coins1 => ("三枚找轻币", "Three Coins"),
    Coins1Rules => ("3 枚金币里有 1 枚假币，它比真币轻。天平只能用 1 次，找出它。", "One of 3 gold coins is a fake, lighter than the rest. You may weigh once. Find it."),
    Coins1Win => ("1 枚对 1 枚：哪边轻就是哪枚；平了，就是没上秤的那枚。", "One against one: the lighter side holds it, and if they balance, it is the coin left off."),
    Coins2 => ("八枚找轻币", "Eight Coins"),
    Coins2Rules => ("8 枚金币里有 1 枚偏轻的假币。天平只能用 2 次。", "One of 8 gold coins is a light fake. You may weigh twice."),
    Coins2Win => ("3 对 3，把硬币分成三堆，每堆不超过 3 枚，再称一次正好够。2 次最多能从 9 枚里找出它。", "Three against three splits the coins into piles of at most 3, and one more weighing settles any pile. Two weighings can handle up to 9 coins."),
    Coins3 => ("是轻是重", "Light or Heavy?"),
    Coins3Rules => ("3 枚金币里有 1 枚假币，不知道它偏轻还是偏重。称 2 次，找出它，还要说出轻重。", "One of 3 gold coins is a fake, lighter or heavier, nobody knows. Weigh twice to find it and tell which."),
    Coins3Win => ("不知轻重时，2 次正好能查清 3 枚，多一枚就不够了。", "Not knowing light or heavy, two weighings can sort out exactly 3 coins, and not one more."),
    Coins4 => ("借一枚真币", "A Coin You Trust"),
    Coins4Rules => ("4 枚可疑的金币，外加 1 枚确定是真的绿色真币。不知轻重，称 2 次。", "Four suspect gold coins, plus one green coin known to be real. Light or heavy unknown; weigh twice."),
    Coins4Win => ("有了真币，两边就能放不一样多的可疑硬币，2 次查清 4 枚。没有它就做不到。", "With a real coin to help, the pans can hold different numbers of suspects, and two weighings sort out 4. Without it, they cannot."),
    Coins5 => ("十二枚", "Twelve Coins"),
    Coins5Rules => ("12 枚金币里有 1 枚假币，不知轻重。称 3 次，找出它，还要说出轻重。", "One of 12 gold coins is a fake, lighter or heavier. Weigh three times to find it and tell which."),
    Coins5Win => ("这就是有名的十二枚硬币问题。第一次要 4 对 4，3 次最多查清 12 枚。", "This is the famous twelve-coin problem. It opens four against four, and three weighings handle at most 12 coins."),
    Coins6 => ("十三枚", "Thirteen Coins"),
    Coins6Rules => ("13 枚可疑的金币，外加 1 枚真币。不知轻重，称 3 次。", "Thirteen suspect gold coins and one real coin. Light or heavy unknown; weigh three times."),
    Coins6Win => ("这是 3 次的极限：3 次称只有 27 种结果，13 枚有 26 种答案，14 枚就有 28 种了。", "That is the limit for three weighings: they give 27 outcomes, 13 coins have 26 answers, and 14 coins would have 28."),
    CoinsCount => ("称 {k}/{n}", "{k}/{n} weighed"),
    CoinsWeigh => ("称一下", "Weigh"),
    CoinsMove => ("换盘", "Move"),
    CoinsLeftPan => ("放左盘", "Left pan"),
    CoinsRightPan => ("放右盘", "Right pan"),
    CoinsUneven => ("两边要放一样多", "Both pans need the same number of coins"),
    CoinsEmpty => ("先把硬币放上天平", "Put coins on the pans first"),
    CoinsBalanced => ("平衡", "even"),
    CoinsLeftDown => ("左边沉", "left"),
    CoinsRightDown => ("右边沉", "right"),
    CoinsLog => ("称法记录", "Weighings"),
    CoinsGenuineShort => ("真", "R"),
    CoinsFoundLight => ("就是它！{n} 号偏轻", "Got it! Coin {n} is light"),
    CoinsFoundHeavy => ("就是它！{n} 号偏重", "Got it! Coin {n} is heavy"),
    CoinsUnsolved => ("还没破案", "Case not closed"),
    CoinsMaybeLight => ("{n} 号偏轻？", "Coin {n} light?"),
    CoinsMaybeHeavy => ("{n} 号偏重？", "Coin {n} heavy?"),
    CoinsBothFit => ("这两种答案都还说得通。", "Both answers still fit."),
    CoinsRetry => ("重来", "Try again"),
    CoinsTooLate => ("剩下的次数已经不够了，从头再来吧", "Not enough weighings left; start over"),
    CoinsHintEach => ("左右各放 {k} 枚，另外 {r} 枚先不上秤。再按 X 帮你摆好。", "Put {k} on each pan and keep {r} off the scale. Press X again to set them out."),
    CoinsHintEachAll => ("左右各放 {k} 枚。再按 X 帮你摆好。", "Put {k} on each pan. Press X again to set them out."),
    CoinsHintPans => ("左盘放 {left}，右盘放 {right}。再按 X 帮你摆好。", "Left pan: {left}. Right pan: {right}. Press X again to set them out."),
    CoinsKindUnknown => ("{k} 枚不知轻重的", "{k} unknown"),
    CoinsKindLight => ("{k} 枚可能偏轻的", "{k} maybe light"),
    CoinsKindHeavy => ("{k} 枚可能偏重的", "{k} maybe heavy"),
    CoinsKindClear => ("{k} 枚清白的", "{k} cleared"),
    CoinsAnd => ("、", ", "),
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
    TileSourceIdea => ("MathPuzzle 的多格形专页汇总了十二种五格骨牌及其拼铺问题。这里设计了七块棋盘：3×5、4×5、5×6 三个小盒子，5×12 接力铺板，6×10 完整铺板，8×8 中空棋盘，还有两个 5×6。", "MathPuzzle's Polyforms page covers the twelve pentominoes and links to tiling puzzles. This game builds seven boards on them: 3×5, 4×5 and 5×6 boxes, an assisted 5×12 board, a full 6×10 board, an 8×8 board with a hole, and two 5×6 boxes."),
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
    MusicOn => ("音乐：开", "Music: on"),
    MusicOff => ("音乐：关", "Music: off"),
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
    MagicName => ("魔方阵", "Magic Squares"),
    MagicBlurb => ("每行、每列、对角线都相等的数字方阵", "Every row, column and diagonal adds up the same"),
    QueensName => ("皇后谜题", "Queens"),
    QueensBlurb => ("让皇后和平共处，再挑战控盘与共线", "Keep the queens at peace, then guard the whole board"),
    GracefulName => ("优雅树", "Graceful Trees"),
    GracefulBlurb => ("给树标号，凑齐所有的差：一个未解之谜", "Label a tree so every difference appears: an open problem"),
    HintFill => ("填/擦", "Fill/clear"),
    HintPickNumber => ("选数", "Pick"),
    HintCancel => ("取消", "Cancel"),
    HintQueen => ("放/拿皇后", "Add/remove"),
    NumberUsed => ("这个数已经用过了", "That number is already used"),
    NumberGiven => ("这个数是题目给的", "That number is part of the puzzle"),
    NumberHintPlace => ("这里填这个数", "This number goes here"),
    NumberHintMove => ("这个数先拿走试试", "Try taking this one out"),
    MagicGoalSum => ("每条线的和", "Every line adds up to"),
    MagicGoalProduct => ("每条线的乘积", "Every line multiplies to"),
    MagicAlmost => ("填满了，但还有线不相等", "All filled, but some lines don't match"),
    M1Name => ("洛书", "Lo Shu"),
    M1Rules => ("每行、每列和两条对角线的和都是 15。填上缺的四个数。", "Every row, column and both diagonals add up to 15. Fill in the four missing numbers."),
    M1Win => ("这就是洛书：中国古老传说里的三阶幻方。", "This is Lo Shu, the 3×3 magic square from an ancient Chinese legend."),
    M2Name => ("只给两个数", "Two Clues"),
    M2Rules => ("只给了两个数。用 1 到 9 填满方阵，让每条线的和都是 15。", "Only two numbers are given. Fill the grid with 1 to 9 so every line adds up to 15."),
    M2Win => ("你从两个数推出了整个三阶幻方！", "You rebuilt the whole square from just two clues!"),
    M3Name => ("从零开始", "From Scratch"),
    M3Rules => ("空空的方阵。用 1 到 9 拼出三阶幻方。中间应该放几？", "An empty grid. Build a 3×3 magic square from 1 to 9. What belongs in the middle?"),
    M3Win => ("三阶幻方的中心总是 5。转一转、翻一翻，一共只有 8 种样子。", "The centre is always 5. Counting turns and flips, there are only 8 such squares."),
    M4Name => ("丢勒的幻方", "Dürer's Square"),
    M4Rules => ("1514 年，画家丢勒在版画《忧郁 I》里刻下了这个 4×4 幻方。补全它，每条线的和都是 34。", "In 1514 Albrecht Dürer engraved this 4×4 square in Melencolia I. Complete it so every line adds up to 34."),
    M4Win => ("看底行中间：15、14，正是这幅版画完成的年份 1514。", "Look at the bottom row: 15 and 14, the year Dürer made the engraving."),
    M5Name => ("四阶大挑战", "4×4 Challenge"),
    M5Rules => ("只留下了年份 1514。用 1 到 16 填满 4×4 方阵，每行、每列和两条对角线的和都是 34。", "Only the year 1514 is left. Fill the 4×4 grid with 1 to 16 so every row, column and diagonal adds up to 34."),
    M5Win => ("4×4 幻方一共有 880 种，Frenicle 在 1693 年就把它们全部数了出来。", "There are 880 magic squares of order 4. Frenicle listed them all in 1693."),
    M6Name => ("乘法幻方", "Times Square"),
    M6Rules => ("用 1、2、4 一直到 256 这九个数，让每行、每列和两条对角线的乘积都是 4096。它们都是 2 的乘方：相乘就是把指数相加。", "Use 1, 2, 4 up to 256 so every row, column and diagonal multiplies to 4096. They are all powers of two, so multiplying adds their exponents."),
    M6Win => ("4096 是 2 的 12 次方：把每个数换成指数，乘法幻方就变回了加法幻方。", "4096 is 2 to the 12th. Swap each number for its exponent and you have an ordinary magic square."),
    QPeaceRules => ("放 {q} 个皇后，让她们谁也吃不到谁：同一行、同一列、同一条斜线上都不能有两个皇后。", "Place {q} queens so none can capture another: no two in a row, a column or a diagonal."),
    QCoverRules => ("只用 {q} 个皇后守住整个 {n}×{n} 棋盘：每一格要么有皇后，要么被皇后攻击到。", "Guard the whole {n}×{n} board with only {q} queens: every square holds a queen or is attacked by one."),
    QLineRules => ("放 {q} 个互不攻击的皇后，而且任意三个皇后都不能在一条直线上，任何斜率都算。", "Place {q} peaceful queens with no three on one straight line, at any slope."),
    Q1Name => ("4×4 小棋盘", "4×4 Board"),
    Q1Win => ("4×4 棋盘上只有 2 种放法，而且互为镜像。", "A 4×4 board has only 2 answers, and they mirror each other."),
    Q2Name => ("五个皇后", "Five Queens"),
    Q2Win => ("5×5 棋盘上一共有 10 种和平放法。", "A 5×5 board has 10 peaceful arrangements."),
    Q3Name => ("六个皇后", "Six Queens"),
    Q3Win => ("6×6 上只有 4 种放法，比 5×5 还少！", "Only 4 answers on 6×6, fewer than on 5×5!"),
    Q4Name => ("八皇后", "Eight Queens"),
    Q4Win => ("经典八皇后一共有 92 种放法，19 世纪就被全部找到了。", "The classic puzzle has 92 answers, all found in the 19th century."),
    Q5Name => ("五后控盘", "Five Guards"),
    Q5Win => ("5 个皇后就能守住整个国际象棋棋盘，4 个可不够。", "Five queens guard a whole chessboard. Four never can."),
    Q6Name => ("不三点共线", "No Three in Line"),
    Q6Win => ("92 种八皇后里，只有 8 种做到了没有三个共线。", "Of the 92 answers, only 8 have no three queens in line."),
    QueenLimit => ("最多只能放 {q} 个皇后", "Only {q} queens allowed"),
    QueenClash => ("有皇后能互相吃到", "Some queens can capture each other"),
    QueenLine => ("有三个皇后连成了一条线", "Three queens stand in a line"),
    QueenUncovered => ("还有格子没被守住", "Some squares are unguarded"),
    QueenGuarded => ("已守住 {k}/{n} 格", "{k}/{n} squares guarded"),
    QueenPairs => ("{k} 对皇后会打架", "{k} pairs can capture"),
    QueenLines => ("{k} 组三点共线", "{k} lines of three"),
    QueenCalm => ("和平共处", "All at peace"),
    QueenHintPlace => ("试试在这里放一个皇后", "Try a queen here"),
    QueenHintMove => ("这个皇后先拿走试试", "Try removing this queen"),
    GracefulRules => ("在圆圈里写 0 到 {m} 中不同的数。每条线显示两端的差，要让这些差正好是 1 到 {m}，不重也不漏。", "Write different numbers from 0 to {m} in the circles. Each line shows the difference of its ends; make them exactly 1 to {m}, none repeated."),
    GracefulGoal => ("要凑齐的差", "Differences to find"),
    GracefulUse => ("数字 0 到 {m}，每个最多用一次", "Numbers 0 to {m}, each used at most once"),
    GracefulRepeat => ("有两条线的差一样了", "Two lines show the same difference"),
    G1Name => ("小路", "A Path"),
    G1Win => ("每条小路都能优雅地标号：从两头往中间跳着写。", "Every path is graceful: hop from the ends towards the middle."),
    G2Name => ("星星", "A Star"),
    G2Win => ("星形树的秘诀：中间写 0 或最大的数，差就全齐了。", "The star's secret: put 0 or the largest number in the middle."),
    G3Name => ("双叉树", "Two Forks"),
    G3Win => ("完成！优雅的标号常常不止一种。", "Done! Graceful labellings often come in several ways."),
    G4Name => ("毛毛虫", "Caterpillar"),
    G4Win => ("去掉叶子就成了一条路的树叫毛毛虫树，它们已被证明都是优雅的。", "Trees that become a path without their leaves are caterpillars, and all of them are proved graceful."),
    G5Name => ("大树", "Big Tree"),
    G5Win => ("这棵树没有现成的公式，全靠你的推理。", "No formula for this one: that was pure reasoning."),
    G6Name => ("雪花", "Snowflake"),
    G6Win => ("优雅树猜想说每棵树都能这样标号。电脑已验证到 35 个点，但还没有人证明它。", "The Graceful Tree Conjecture says every tree can be labelled this way. Computers checked trees up to 35 vertices, but nobody has proved it."),
    MagicSourceName => ("乘法幻方 Times Square Magic", "Times Square Magic"),
    MagicSourceBy => ("Ed Pegg Jr.《Math Games: Times Square Magic》，2005 年，MathPuzzle.com", "Ed Pegg Jr., “Math Games: Times Square Magic”, 2005, MathPuzzle.com"),
    MagicSourceIdea => ("文章从丢勒版画里的幻方讲起，提到 Frenicle 在 1693 年数出了全部 880 个四阶幻方，又介绍了乘法幻方：每条线相乘都相等。我们用洛书和丢勒幻方热身，最后挑战一个乘法幻方。", "The column starts from the square in Dürer's engraving, recalls Frenicle's count of all 880 squares of order 4 in 1693, and presents multiplicative magic squares, where every line has the same product. We warm up with Lo Shu and Dürer, then take on a times square."),
    QueensSourceName => ("棋盘任务 Chessboard Tasks", "Chessboard Tasks"),
    QueensSourceBy => ("Ed Pegg Jr.《Math Games: Chessboard Tasks》，2005 年，MathPuzzle.com", "Ed Pegg Jr., “Math Games: Chessboard Tasks”, 2005, MathPuzzle.com"),
    QueensSourceIdea => ("文章列出了许多棋盘上的皇后难题，比如用 5 个皇后守住整个棋盘，在 8×8 棋盘上放 8 个互不攻击、也没有三个共线的皇后。我们从小棋盘的和平皇后开始，一步步走到这两道难题。", "The column lists many queen problems, such as guarding a whole chessboard with five queens, and placing eight peaceful queens with no three in line. We start with peaceful queens on small boards and climb to those two."),
    GracefulSourceName => ("优雅树 Graceful Trees", "Graceful Trees"),
    GracefulSourceIdea => ("这篇文章的标题里就有 Gracefulness：稀疏尺的刻度和树的优雅标号是同一类问题。优雅树猜想至今没有被证明，我们挑了几棵树请你亲手试试。", "Gracefulness is in the column's title: the marks of a ruler and the labels of a graceful tree are the same kind of problem. The Graceful Tree Conjecture is still unproved; we picked a few trees for you to try."),
    CoinsSourceName => ("TROY 称币游戏", "TROY"),
    CoinsSourceBy => ("Ed Pegg Jr. 设计的 TROY，1999 年，MathPuzzle.com", "TROY by Ed Pegg Jr., 1999, MathPuzzle.com"),
    CoinsSourceIdea => ("TROY 是一个双人称币游戏：每枚硬币里可以装 0、1 或 2 个砝码，只能靠天平分出轻重，先把对手的硬币全部分清的人赢。我们受它启发，做成经典的找假币：只有一枚不一样，称的次数有限。", "TROY is a two-player weighing game: each coin may hold no, one or two weights, only a balance tells them apart, and whoever sorts out the other player's coins first wins. Inspired by it, we made the classic fake-coin hunt: one odd coin, a few weighings."),
    DiceSourceName => ("比赛骰子 Tournament Dice", "Tournament Dice"),
    DiceSourceBy => ("Ed Pegg Jr.《Math Games: Tournament Dice》，2005 年，MathPuzzle.com", "Ed Pegg Jr., “Math Games: Tournament Dice”, 2005, MathPuzzle.com"),
    DiceSourceIdea => ("专栏问的正是“你先挑一颗，我再挑一颗”：三颗骰子转着圈赢。第 4、5 关用的是专栏里那套骰子，以及两颗一起扔就整圈反过来的玩法。洛书骰子、四颗骰子（专栏提到的 Efron 骰子）和设计骰子是我们加的。", "The column asks exactly this: you pick a die, then I pick mine, and the three dice beat each other in a circle. Levels 4 and 5 use the column's dice and its twist that rolling two at once turns the circle around. The Lo Shu dice, the four dice (Efron's, which the column mentions) and the design level are our own additions."),
    PackingSourceName => ("正方形装箱 Square Packing", "Square Packing"),
    PackingSourceBy => ("Ed Pegg Jr.《Math Games: Square Packing》，2003 年，MathPuzzle.com", "Ed Pegg Jr., “Math Games: Square Packing”, 2003, MathPuzzle.com"),
    PackingSourceIdea => ("专栏讲的是用大小不同的正方形拼成正方形。我们受它启发，改成把一样大的小方块装进最小的正方形盒子；各个数量的最好纪录来自 Erich Friedman 整理的《Packing Unit Squares in Squares》。", "The column is about building squares out of smaller squares. Inspired by it, we pack equal unit squares into the smallest square box; the best known boxes come from Erich Friedman's survey “Packing Unit Squares in Squares”."),
    RollingSourceName => ("多状态迷宫 Multi-state Mazes", "Multi-state Mazes"),
    RollingSourceBy => ("Ed Pegg Jr.《Math Games: Multi-state Mazes》，2003 年，MathPuzzle.com", "Ed Pegg Jr., “Math Games: Multi-state Mazes”, 2003, MathPuzzle.com"),
    RollingSourceIdea => ("专栏介绍了 Robert Abbott 发明的带规则迷宫，还提到他和 Erich Friedman 做的翻滚木块迷宫：能怎么走，取决于你此刻的姿态。我们受它启发，设计了自己的翻滚木块盘面。", "The column presents Robert Abbott's mazes with rules and points to his and Erich Friedman's rolling-block mazes, where the moves you have depend on how you stand. Inspired by them, we designed our own rolling-block boards."),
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
