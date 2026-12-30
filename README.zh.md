[English](README.md) | **简体中文** | [日本語](README.ja.md)

# DDT

回合制的抛物线射击：算角度、算力度、算风，每一炮都会把地面挖掉一块。一到三个位子一起闯副本，打一堆稀奇古怪的怪，每个位子可以是人，
也可以是电脑；也能一对一。

![三个人打古树](docs/images/play.jpg)

跟别的不一样的地方：

- **每一关有一个把戏。** 队长只有正面硬。古树发光的时候可以打断它。美杜莎睁眼之前会先说，赶紧转过身去。怪下一步要干什么，写在它头上。
- **什么都不带走。** 没有装备，没有等级。每一关开始前三选一挑个强化，隔一阵子掉个补给箱，下一次又从头开始。
- **纸飞机。** 每三个回合能飞一次，一关三次。飞到别处以后，这一回合照样能开炮。
- **瞄准要自己练。** 只画出弹道最开头的一小段。上一炮的轨迹会留着，力度条上记着前两次用了多少力。
- **电脑玩家是单独的程序。** 它知道的跟人看得见的一样多，用一套很短的文字协议回答。用什么语言写都行。

现在有五个副本，一共十八关，都有普通和困难两档；一对一有五张对战地图。每一场都会录下来，可以重看。游戏有中文、英文、日文，第一次打开跟着
Windows 的语言。DDT 是暂时的名字。

| | |
|---|---|
| ![标题](docs/images/title.jpg) | ![选副本](docs/images/dungeons.jpg) |
| 标题 | 选副本 |
| ![强化](docs/images/cards.jpg) | ![虫潮](docs/images/swarm.jpg) |
| 每一关前三选一 | 第一关，虫子从两边来 |
| ![老神庙](docs/images/temple.jpg) | ![字母地牢](docs/images/letters.jpg) |
| 老神庙，立一堵冰墙挡火龙 | 字母地牢，向最早的地牢游戏致敬 |
| ![高塔](docs/images/tower.jpg) | ![果园](docs/images/orchard.jpg) |
| 高塔，塔心一轮只让你打这么多 | 不讲理的果园，果子专往人头上掉 |
| ![双浮岛](docs/images/islands.jpg) | ![青丘](docs/images/mound.jpg) |
| 一对一，两座浮在天上的岛 | 一对一，中间的山丘可以挖穿 |

## 怎么玩起来（Windows）

到 [Releases](../../releases) 下载 `DDT-v0.2.0-windows.zip`，解压，双击 `ddt-game.exe`。标题里选「挑战副本」，挑一个，再点「选择队员」和
「开始」。第一个位子是你，另外两个是电脑队友。头一次进关可能要等十秒左右，Windows 在检查新文件。

自己编译：装好 [Rust](https://rustup.rs/) 1.100.1（MSVC 工具链），在仓库文件夹里用 PowerShell 运行：

```powershell
cargo build --release --locked --workspace --bins
target/release/ddt-game.exe
```

## 玩法

| 键 | |
|---|---|
| ← → | 点一下转身，按住往前爬 |
| ↑ ↓ | 角度 |
| 空格 | 按住蓄力，松开开炮 |
| 1 2 3 4 5 | 连发、三叉、增伤、冰弹、治疗 |
| F | 下一发坐纸飞机 |
| Z X C V | 跟队友说：救我、打这个、我去捡箱子、等一下 |
| P | 跳过正在演的，或者结束回合 |
| Tab | 按住看标尺和大家的血 |
| Esc | 暂停 |

- 每回合 100 点体力，爬和用道具都要花。省下来的体力会让你下一次早点轮到。最上面一排是接下来的行动顺序。
- 炮弹落得越近越疼。打不打得中都会炸出坑，脚下空了就会掉下去。
- 倒下以后变成鬼魂接着飘，可以把箱子带给活着的人。
- 语言和所有的键都能在「游戏设置」里改，菜单也能用鼠标点。

数字都在 [config/rules.toml](config/rules.toml)，每只怪、每个副本在 [config](config) 里各有一个文件。

## 写一个自己的电脑玩家

在 `bots/` 下面建一个文件夹，放进程序和 [bot.toml](bots/basic/bot.toml)，菜单里就会多出它。轮到它的时候，它收到一行 JSON，写着地形、
场上有谁、怪接下来要干什么；它回答要做的事：走、瞄、用道具、飞、开炮。[协议](docs/bot-protocol.md)都写着，
[例子](bot-basic/src/main.rs)里用到了。

`ddt-runner.exe` 不开画面，一口气打几百场，把结果数出来：

```powershell
.\ddt-runner.exe --mode dungeon --dungeon jungle --seats Basic,Basic,Basic --games 100 --seed 1 --jobs 2
```

## 技术上

- 用 Rust 写。[规则](docs/rules.md)单独是一个库，同样的种子、同样的行动永远得到同样的一场。所以回放只存这两样，每一场存完都会重跑一遍来核对。
- 画面用 [Bevy](https://bevyengine.org/) 0.20.1。它照着每次行动的[事件](docs/events.md)按时间放出来，不改规则。
- [模型和动作](assets/voxel/README.md)都是文字文件。三个人是小方块堆的，别的东西用同一种文字，表面是圆润的。
- 加一只怪只要写一个数据文件，它会新本事的话，再加一个代码文件。[怎么加](docs/monsters.md)。
- 所有的声音和音乐都是仓库里的[程序](tools/sound/README.md)算出来的，没有录音。

`core/` 规则，`protocol/` 跟电脑玩家说话，`runner/` 不开画面的对战，`bot-basic/` 电脑玩家的例子，`game/` 游戏本体，
`assets/` 模型、布景和声音，`tools/` 做这些的小程序。

测试：`cargo test --release --locked`

## 怎么做出来的

代码是跟 AI 编程助手一起写的。规则由作者定，留什么、改什么也由作者决定。

## 许可

[MIT](LICENSE)。Windows 程序里用到的库和它们的许可列在 [LICENSES/libraries.txt](LICENSES/libraries.txt)。
字体是 Noto Sans SC，许可是 [SIL Open Font License](assets/font/OFL.txt)。
