# ALICE Walk ・ 星時計のおさんぽ

**[日本語](#日本語)　·　[简体中文](#简体中文)　·　[English](#english)**　｜　[Releases](https://github.com/minfaox3/ALICE-WALK/releases)　·　Windows x64　·　Rust　·　[MIT](LICENSE)

![アリスが窓の縁をつたい、隣の窓によじ登る様子 ｜ 爱丽丝沿着窗口上沿移动，再爬上旁边的窗口 ｜ Alice swings along a window and climbs onto the next one](docs/alice-walk.gif)

## 日本語

アリスは、開いている窓の上を散歩する Windows デスクトップマスコットです。窓を階段のように並べると、縁に手を掛けてよじ登ったり、星のはしごで上の窓に移ったりします。ひと休みするときは、縁に腰かけて読書やお昼寝をします。

### はじめてのおさんぽ

1. [Releases](https://github.com/minfaox3/ALICE-WALK/releases) から `ALICE-Walk.exe` をダウンロードします。説明書とライセンスも一緒に保存する場合は、名前が `-windows-x64.zip` で終わるファイルを展開してください。
2. 書き込み可能なフォルダで `ALICE-Walk.exe` を起動します。インストールは不要です。初回は「おさんぽ手帳」が開きます。
3. **「遊び場を開く」** を押すと、港の時計塔、星渡りの鉄道橋、月見の天文台の3枚の窓が開きます。絵をダブルクリックすると、その窓へアリスを呼べます。

### 窓の並べ方で変わる動き

- **よじ登り**　同じ画面に2枚の窓を並べ、上の縁にアリスの身長くらいの段差をつけます。隙間は身長の半分以内が目安です。低い窓に乗せて、手帳の「隣の窓によじ登る」を押してみてください。
- **ぶら下がり**　窓を画面の上端に寄せるか最大化し、アリスを縁までドラッグして離します。頭上に余白がなくても、手を交互に持ち替えて進めます。窓を下げると「縁の上に戻る」が使えます。
- **窓の移動と終了**　登っている間に別の窓を閉じても、同じ窓を目指します。つかんでいる窓を閉じたり最小化したりすると、下の足場に降ります。

| 操作 | アリスの反応 |
| --- | --- |
| 左クリック / ドラッグ | 手を振るかジャンプします。ドラッグで別の窓やモニターへ移せます。 |
| 右クリック | 「しぐさ」で動きを選べます。大きさ、歩くペース、透明度、省電力も調整できます。 |
| 「クリックを下の窓に通す」 | アリスの下を操作できます。解除するときは同じ EXE をもう一度開きます。 |
| 「一時停止」 / 「今いる足場にとどまる」 | 「一時停止」はポーズを保ちます。「今いる足場にとどまる」では同じ窓の上を散歩します。 |
| 「終了」 / 「アリスを終了」 | アプリを終了します。手帳の × は手帳だけを閉じます。 |

設定は EXE と同じ場所の `Data\walk.ini` に保存されます。全画面表示中は標準で隠れます。アリスを見失ったら、同じ EXE をもう一度開くとマウスのある画面に戻ります。

アプリは窓の位置、大きさ、表示状態などを利用します。ほかの窓のタイトルや本文の取得、画面の撮影、外部通信、自動起動の登録は行いません。

<details>
<summary>SHA-256 の確認・ビルド・開発ガイド</summary>

ダウンロードしたフォルダで PowerShell を開き、表示された値を同じリリースの `SHA256SUMS.txt` の該当行と照合します。ZIP の場合は展開前のファイル名に置き換えます。

```powershell
Get-FileHash -Algorithm SHA256 .\ALICE-Walk.exe
```

ビルドには Windows x64、Rust 1.88 以降の MSVC ツールチェーン、Visual Studio の C++ ビルドツール、Windows SDK の `rc.exe` を使います。リポジトリのルートで実行してください。

```powershell
cargo test --locked --release
cargo build --locked --release
.\target\release\alice-walk.exe --garden
```

`--garden` は遊び場、`--panel` はおさんぽ手帳を開きます。配布用の EXE、ZIP、ハッシュ一覧は `.\scripts\release.ps1` で `dist/v1.1.0/` に作成できます。実機試験用の `lab` 機能は通常版では無効です。

**コードの読み方**

`src/lib.rs` の実行例は、仮想の窓を1枚作り、アリスに本を読ませます。デスクトップを操作せずに動作を試せます。

- `src/world/` は窓の重なりから足場を計算します。新しい行き先は `World::resolve` で探し、つかんだ窓は `World::track` で追い続けます。
- `src/motion/` は行き先としぐさを決めます。新しいしぐさは `commands.rs` の `Request` と `pose.rs` の `Gesture` からたどれます。ぶら下がりとよじ登りは `edges.rs`、移動中の窓の追跡は `contact.rs` です。
- `src/render/` は `Pose` を受け取り、1フレームを描きます。素材の切り出しは `atlas/`、しぐさごとの描き方は `gait.rs` や `edges.rs` などにあります。
- `src/windows/` は Windows との接点です。窓の列挙は `desktop.rs`、フレーム更新は `runtime/frame.rs`、メニューと手帳の共通操作は `ui/command.rs` にあります。

はしごの途中で窓が閉じるケースだけを試すには、リポジトリのルートで `cargo test --locked --release --test regression motion::climbing` を実行します。描画テストは `tests/rendering/`、紹介動画の生成処理は `tests/preview/` にあります。

</details>

[MIT ライセンス](LICENSE) ・ [依存ライブラリのライセンス](THIRD-PARTY.txt)

---

## 简体中文

爱丽丝是一个在 Windows 窗口之间散步的桌面精灵。把几个窗口排成阶梯，她会跳过空隙，攀上隔壁的窗口，或者沿着星星梯子往上爬。累了，她还会坐在窗口边看书、打个盹。

### 第一次见面

1. 从 [Releases](https://github.com/minfaox3/ALICE-WALK/releases) 下载 `ALICE-Walk.exe`。如果想一并保存说明和许可文件，请下载以 `-windows-x64.zip` 结尾的压缩包并解压。
2. 将程序放在有写入权限的文件夹中，双击 `ALICE-Walk.exe` 即可运行，无需安装。**程序界面为日语**，首次运行会打开散步手册「おさんぽ手帳」。
3. 点击 **「遊び場を開く」**（打开游乐场）。屏幕上会出现三扇风景小窗，分别是港口钟楼、星空铁桥和赏月天文台。双击任意一幅画就能把爱丽丝叫到那扇窗上。

### 试着移动窗口

- **攀上邻窗**　在同一块屏幕上并排放两个窗口，让上沿相差约一个爱丽丝的身高，水平间距尽量控制在半个身高以内。把她放到较低的窗口上，再点击「隣の窓によじ登る」。
- **悬挂横移**　把窗口移到屏幕顶部或将其最大化，再把爱丽丝拖到窗口上沿松手。即使上方没有站立空间，她也能双手交替向前移动。把窗口往下移，留出空间后就能选择「縁の上に戻る」爬回窗顶。
- **关闭窗口**　攀爬时关闭其他窗口，她会继续前往原来的目标。关闭或最小化她正抓着的窗口，她会落到下方的落脚点。

| 操作 | 效果 |
| --- | --- |
| 左键单击 / 拖动 | 单击让她挥手或跳跃。拖动可以把她移到其他窗口或显示器。 |
| 右键 | 在「しぐさ」中选择动作，也可以调整大小、步调、透明度和省电模式。 |
| 「クリックを下の窓に通す」 | 让鼠标点击穿透爱丽丝，直接操作下方的窗口。再次运行同一个 EXE 即可取消。 |
| 「一時停止」 / 「今いる足場にとどまる」 | 前者暂停动作，后者让她留在当前窗口上散步。 |
| 「終了」 / 「アリスを終了」 | 退出程序。点击手册的 × 只会关闭手册。 |

设置保存在 EXE 旁的 `Data\walk.ini` 中。默认情况下，爱丽丝会在全屏应用中隐藏。找不到她时，再次运行同一个 EXE，她就会回到鼠标所在的屏幕。

程序会读取窗口的位置、大小和显示状态等信息。它不会读取其他窗口的标题或正文，不会截屏、联网或设置开机自启。

<details>
<summary>SHA-256 校验、构建和开发指南</summary>

在下载目录中打开 PowerShell，将输出值与同一版本的 `SHA256SUMS.txt` 中相应文件的散列值进行比较。校验 ZIP 时请使用解压前的压缩包文件名。

```powershell
Get-FileHash -Algorithm SHA256 .\ALICE-Walk.exe
```

构建需要 Windows x64、Rust 1.88 或更新版本的 MSVC 工具链、Visual Studio C++ 生成工具和 Windows SDK 中的 `rc.exe`。在仓库根目录运行以下命令。

```powershell
cargo test --locked --release
cargo build --locked --release
.\target\release\alice-walk.exe --garden
```

`--garden` 打开游乐场，`--panel` 打开散步手册。执行 `.\scripts\release.ps1` 可以在 `dist/v1.1.0/` 中生成 EXE、ZIP 和校验文件。用于实机测试的 `lab` 功能默认关闭。

**代码导览**

`src/lib.rs` 中的可运行示例创建一个虚拟窗口，让爱丽丝在上面读书。无需操作真实桌面即可测试。

- `src/world/` 根据窗口的遮挡关系计算落脚点。规划新路线时用 `World::resolve` 查找可见边缘，攀爬过程中用 `World::track` 持续跟踪同一个窗口。
- `src/motion/` 决定路线和动作。添加动作时，可以从 `commands.rs` 中的 `Request` 和 `pose.rs` 中的 `Gesture` 入手。`edges.rs` 负责悬挂和攀爬，`contact.rs` 负责跟踪移动中的窗口。
- `src/render/` 根据 `Pose` 绘制每一帧。`atlas/` 负责裁切素材，`gait.rs`、`edges.rs` 等文件分别绘制不同动作。
- `src/windows/` 负责与 Windows 交互。`desktop.rs` 枚举窗口，`runtime/frame.rs` 更新画面，`ui/command.rs` 统一处理菜单和散步手册的操作。

在仓库根目录运行 `cargo test --locked --release --test regression motion::climbing`，可单独测试攀登梯子时窗口关闭的情况。绘制测试位于 `tests/rendering/`，介绍视频的生成代码位于 `tests/preview/`。

</details>

[MIT 许可证](LICENSE) ・ [第三方依赖许可声明](THIRD-PARTY.txt)

---

## English

Alice is a little Windows desktop companion who walks along the tops of your windows. Arrange two windows like steps and she might jump across, pull herself up by her hands, or climb a ladder of stars. When she needs a break, she sits on a ledge to read or nap.

### First walk

1. Download `ALICE-Walk.exe` from [Releases](https://github.com/minfaox3/ALICE-WALK/releases). For a copy of the guide and license files, download and extract the archive ending in `-windows-x64.zip`.
2. Run `ALICE-Walk.exe` from a folder you can write to. No installation is needed. **The interface is in Japanese.** The notebook (おさんぽ手帳) opens on first launch.
3. Select **遊び場を開く** (Open playground). Three illustrated windows appear with a clock tower, a railway bridge and an observatory. Double-click any picture to call Alice over.

### Try a few window layouts

- **Climb a step.** Put two windows side by side on one monitor, with their top edges about one Alice-height apart. Leave a gap of at most half her height. Place Alice on the lower window and select **隣の窓によじ登る** to watch her climb.
- **Swing along the top.** Maximize a window or move it to the top of your screen. Drag Alice to its upper edge and let go. When there is no room to stand, she moves hand over hand. Lower the window and select **縁の上に戻る** to let her pull herself back up.
- **Close a window.** Closing an unrelated window during a climb leaves her destination unchanged. If you close or minimize the window she is holding, she drops to the next ledge below.

| Control | What it does |
| --- | --- |
| Left-click / drag | Click to make Alice wave or jump. Drag her to another window or monitor. |
| Right-click | Choose an action under **しぐさ**. You can also change size, pace, opacity and power use. |
| クリックを下の窓に通す | Pass clicks through Alice to the window beneath her. Run the same EXE again to turn this off. |
| 一時停止 / 今いる足場にとどまる | Pause the animation, or let Alice keep walking on her current ledge. |
| 終了 / アリスを終了 | Quit the app. The × on the notebook closes only the notebook. |

Settings are stored in `Data\walk.ini` next to the executable. Alice hides during full-screen use by default. If you lose sight of her, run the same EXE again to bring her back to the monitor with your pointer.

The app uses window geometry and visibility. It does not read other windows’ titles or text, capture the screen, connect to the network, or register itself to run at startup.

<details>
<summary>Verify SHA-256, build from source and explore the code</summary>

Open PowerShell in your download folder. Compare the result with the line for the same file in the release’s `SHA256SUMS.txt`. To check the ZIP, substitute the archive’s filename before extracting it.

```powershell
Get-FileHash -Algorithm SHA256 .\ALICE-Walk.exe
```

Use Windows x64, the Rust MSVC toolchain (1.88 or later), Visual Studio C++ Build Tools and the Windows SDK with `rc.exe`. Run these commands from the repository root.

```powershell
cargo test --locked --release
cargo build --locked --release
.\target\release\alice-walk.exe --garden
```

Use `--garden` for the playground or `--panel` for the notebook. Run `.\scripts\release.ps1` to build the EXE, ZIP and checksum file under `dist/v1.1.0/` for this version. The `lab` feature is for live testing and is disabled in normal builds.

**Finding your way around the code**

The runnable example in `src/lib.rs` creates a simulated window and asks Alice to read. It leaves your desktop untouched.

- `src/world/` computes ledges from overlapping windows. Use `World::resolve` to plan a new route and `World::track` to follow a window during a climb.
- `src/motion/` chooses routes and gestures. To add an action, start with `Request` in `commands.rs` and `Gesture` in `pose.rs`. Hanging and climbing live in `edges.rs`. The logic for following a moving window lives in `contact.rs`.
- `src/render/` draws one frame from a `Pose`. The `atlas/` directory defines sprite cutouts. Files such as `gait.rs` and `edges.rs` draw each group of motions.
- `src/windows/` connects the app to Windows. See `desktop.rs` for window enumeration, `runtime/frame.rs` for frame updates and `ui/command.rs` for actions shared by the menu and notebook.

Run `cargo test --locked --release --test regression motion::climbing` from the repository root to test what happens when windows close during a ladder climb. See `tests/rendering/` for drawing tests and `tests/preview/` for the preview video generator.

</details>

[MIT license](LICENSE) ・ [Third-party notices](THIRD-PARTY.txt)
