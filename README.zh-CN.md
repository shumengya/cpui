<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/logo-dark.svg">
    <img src="docs/images/logo.svg" width="72" alt="CPUI">
  </picture>
  <h1>CPUI</h1>
  <p>原生 Rust 桌面应用框架，完全在 CPU 上渲染。</p>
  <p>
    <a href="https://cpui.io/zh-cn/">官网</a> ·
    <a href="https://cpui.io/zh-cn/guides/guide/">文档</a> ·
    <a href="https://cpui.io/zh-cn/components/">组件</a> ·
    <a href="README.md">English</a>
  </p>
  <p>
    <a href="https://github.com/DEEIX-AI/cpui/actions/workflows/ci.yml"><img src="https://github.com/DEEIX-AI/cpui/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue.svg" alt="License"></a>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/rust-1.89%2B-orange.svg" alt="Rust 1.89+"></a>
  </p>
</div>

> **这个仓库是一个独立开发的 fork。** 它基于 DEEIX-AI 的 [CPUI](https://github.com/DEEIX-AI/cpui)，不是官方项目。见[关于这个仓库](#关于这个仓库)。

CPUI 是用于 Rust 桌面应用的原生界面框架。它完全在 CPU 上渲染，不依赖 GPU，一个 800×600 的窗口仅占用 27 MB 内存。

<p>
  <img src="docs/images/gallery-light.png" width="49%" alt="浅色主题下的组件一览">
  <img src="docs/images/gallery-dark.png" width="49%" alt="深色主题下的组件一览">
</p>

> **CPUI 0.1 是第一个正式版本系列**。各平台的支持情况见[平台](#平台)。

## 关于这个仓库

这个仓库以自己的开发为主线。改动先做在这里，不逐个提交地跟随上游：隔一段时间拉取一次上游，值得要的改动合并进来，或者按这里的做法重做。两边做法不同的地方，以这个仓库为准。

它从上游 0.1.2 之后的 `dev` 开始。下面这些是那时上游还没有的，都来自在 CPUI 上做一个 Android 桌面、并在真机上运行的经验：

- **Android 上跟上屏幕的刷新。** 直接画进窗口自己的缓冲，出帧跟随屏幕刷新。在 1440×3200、120 Hz 的手机上，组件展示程序甩动后每秒上屏 120 帧，原来是 34 到 39 帧。
- **Android 的习惯。** 返回键相当于 Esc；甩动后的滑行和 Android 自己的列表一致。
- **安全区。** 对话框、面板、抽屉和菜单让开系统栏和键盘。
- **列表。** 各行高度可以不同，可以把某一行放到列表顶部，拖动时可以按距离滚动。
- **点在装饰上。** 点击可点的卡片里的图标、图片或头像，算作点击卡片。
- **图片。** 画一帧以不透明像素为主的图片（如图标），快到约 2.6 倍。

每一项的说明见[更新日志](CHANGELOG.md)。代码沿用上游的[许可](#许可)。CPUI 的名称和标识属于上游项目，不随代码一同许可：按 [`TRADEMARKS.md`](TRADEMARKS.md)，对外分发的 fork 需要使用自己的名称。

## 特点

- **原生。** 应用编译为本机程序，不依赖浏览器或脚本运行时。窗口、输入法、剪贴板、文件对话框和无障碍均使用操作系统自身的接口。
- **轻量。** 空闲的 800×600 窗口占用 27 MB 内存。`hello` 示例的可执行文件为 2 MB，在 macOS 上调用 `run` 后 100 ms 内显示窗口。
- **高效。** 窗口空闲时不绘制，内容变化时只重绘受影响的区域。完整绘制一帧 800×600 画面约需 0.1 ms，滚动十万行列表每帧约需 0.2 ms。见[性能](https://cpui.io/zh-cn/guides/performance/)。
- **即时模式。** 界面是应用状态的函数。组件在调用处返回结果，`if ui.button("保存").clicked()` 即构成完整的点击处理，应用数据无需与界面同步。
- **链式样式。** 布局和外观通过 `.p(24).gap(12)` 这样的链式方法设置。主题是一组具名的颜色和尺寸，提供浅色、深色两种外观和五种灰阶。
- **40+ UI 组件**，包括支持排序与多选的表格、树、虚拟列表、可搜索的选择框、日期与颜色选择器、对话框、侧边面板、菜单和提示消息。

## 优点、不足和适用场景

下面的评价来自在 CPUI 上做一个 Android 桌面并在真机上运行的经验，也参照了上游在桌面平台上的测量。标“手机”的数字是用这个仓库在 Redmi K60 Pro（Android 14，1440×3200，120 Hz）上测的，其余取自上游在 Apple M4 Pro 上的测量，见[性能](docs/zh-CN/performance.md)。

### 优点

- **体积小，启动快。** `hello` 示例是一个 2 MB 的可执行文件，窗口在 100 ms 内出现。那个桌面的安装包是 2.8 MB；123 个应用的图标按原尺寸全部留在内存里时，占用 52 到 58 MB（手机）。
- **空闲时没有开销。** 画面不变就不出帧，也不占处理器：空闲 3 秒出 0 帧、CPU 时间 0 ms（手机）。
- **变化少时很快。** 只重绘变了的部分。悬停一个按钮 0.015 ms，800×600 整帧 0.1 ms。
- **跟得上 120 Hz 的手机。** 滚动时整屏 460 万像素全部重画，一帧从开始到提交约 5 ms；甩动和拖动都是每秒 120 帧（手机）。
- **不用 GPU。** 没有着色器要编译，不依赖显卡驱动，各台机器画出的像素相同，在虚拟机里、远程桌面上也能运行。
- **模型简单。** 界面是应用状态的函数，组件在声明的那一行返回结果，不需要另外维护一份与界面同步的状态。
- **不开窗口就能测试。** 应用可以在离屏环境里逐帧运行，测试直接点击界面、读取像素和无障碍树。那个桌面的测试会打开抽屉、把图标拖进分组、检查背景确实半透明。
- **代码改得动。** 代码量小，读得通。这个仓库为 Android 加的呈现器、出帧节奏、滑行曲线和安全区，是在几天内写完并量过的。

### 不足

- **每个像素都由处理器画。** 一帧的开销随分辨率和变化的面积增长。上面那 5 ms 的滚动帧，在 120 Hz 屏幕给的 8.3 ms 里余量不多；画面再重一些、手机再慢一些就会掉帧。桌面上，6K 分辨率下滚动列表在 M4 Pro 上是 0.5 ms，在开发这个仓库用的那台旧一些的 PC 上约 4.3 ms。
- **没有 GPU 特效。** 除阴影外没有模糊，暂时没有渐变；视频和 3D 要作为子图层嵌入，这在计划中，还没有。大面积持续动画不是它擅长的负载。
- **有些形状很贵。** 圆角描边是逐像素算的：一屏圆角的分组边框在手机上每帧要 9 ms，那个桌面后来改用四条色块加四个小的角位图来画。
- **Android 上有变化的帧要整帧重画。** 那里无从知道窗口缓冲里原来的内容，桌面平台上的局部重绘用不上。
- **手机平台还很新。** 上游把 iOS 和 Android 标为实验性。这个仓库只在一台 Android 手机上跑过，没有在 iOS 上跑过。触摸只跟一根手指，没有捏合等多指手势。Android 上文件对话框暂时没有结果；在测试机上，`uiautomator` 读不到它的无障碍树。
- **立即模式要求守规矩。** 一帧里界面可能声明三遍，所以副作用要先记下、声明完再执行；组件的位置是上一帧的；很长的内容必须走列表、树或表格，它们只构建看得见的部分；自己绘制的区域要给出修订号，否则每帧都重画。
- **年轻，还在变。** 版本是 0.1：接口在各版本之间还会改，第三方组件很少，系统菜单、托盘图标、全局快捷键这类桌面集成还没有。这个仓库和上游也有差异，以后要取上游的新改动得做合并。

### 一帧要多快

要流畅，每一帧都得在屏幕的一个刷新周期内画完并提交，所以刷新周期就是硬上限。实际要留余量，目标定在周期的三分之二以内。

| 刷新率 | 一个刷新周期（硬上限） | 稳妥的目标（三分之二） | 宽裕的目标（四分之一） |
|---|---|---|---|
| 60 Hz | 16.7 ms | 11 ms | 4.2 ms |
| 100 Hz | 10.0 ms | 6.7 ms | 2.5 ms |
| 120 Hz | 8.3 ms | 5.5 ms | 2.1 ms |
| 165 Hz | 6.1 ms | 4.0 ms | 1.5 ms |

周期是 1000 除以刷新率。三分之二是在手机上得到的经验线：那个桌面一帧约 5 ms，占 120 Hz 周期的 60%，能保持每秒 120 帧；之前有一个版本一帧 6.6 ms，占 79%，掉帧就多了。系统的合成器要占用每个周期的一部分，调度也不是分毫不差的。四分之一是 Winc 给滚动一帧定的预算。在 165 Hz 下，那个桌面的一帧会占到周期的 82%，这一点没有实测过。

这里说的是画一帧的时间，不是从手指到屏幕的延迟。那个延迟由系统决定：在手机上 120 Hz 时，一帧提交之后 17 到 19 ms 才上屏，约两个刷新周期，画这一帧用 4 ms 还是 6 ms 都一样。

### 适用场景

适合：

- **画面大多静止的工具**：设置面板、桌面启动器、文件管理器、日志查看器、仪表盘，以及编辑器，例如渲染层的出处 [Winc](https://github.com/DEEIX-AI/Winc)。
- **要秒开、要小的应用**：内存或安装包有严格预算，机器没有可用的 GPU，自助终端、虚拟机、远程桌面。
- **以列表、表格、树为主的界面**：十万行和一百行的开销一样。
- **小而专一的 Android 应用**：在意 3 MB 的安装包和几十 MB 的内存，并且能在目标机型上实测。

不适合：

- **游戏、视频、地图和 3D**，以及任何大面积持续动画、或者需要模糊和渐变的界面。
- **内容丰富的手机应用**：现在就需要多指手势、平台的无障碍支持、富媒体，或者要覆盖很多机型。
- **网页内容**：没有 WebView。
- **现在就需要稳定接口的团队。**

## 快速开始

```toml
[dependencies]
cpui = "0.1.2"
```

```rust
use cpui::{App, Options, Ui};

#[derive(Default)]
struct Counter {
    count: u32,
    name: String,
}

impl App for Counter {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().p(24).gap(12).children(|ui| {
            ui.heading(format_args!("点击了 {} 次", self.count));
            if ui.button("点击").primary().clicked() {
                self.count += 1;
            }
            ui.text_input(&mut self.name).placeholder("名字");
            ui.progress((f64::from(self.count) / 10.0).min(1.0)).w(200);
        });
    }
}

fn main() -> Result<(), cpui::Error> {
    cpui::run(Options::default(), Counter::default())
}
```

[入门指南](https://cpui.io/zh-cn/guides/guide/)逐步构建第一个应用。

## 组件

| 分类 | 组件 |
|---|---|
| 文字与展示 | 文字、图标、图片、头像、徽章、提示条、按键、骨架屏、加载指示器、进度条、空状态 |
| 输入与控件 | 按钮、切换按钮、切换按钮组、复选框、单选框、开关、滑块、范围滑块、颜色选择器、数字输入框、文本输入框、多行文本框、选择框、组合框、日期选择器、日历、标签页、侧栏项、折叠面板、手风琴 |
| 表单 | 字段、表单 |
| 数据 | 列表、表格、树 |
| 弹出层与菜单 | 弹出框、对话框、侧边面板、抽屉、警告对话框、下拉菜单、右键菜单、菜单栏、提示消息、提示文字 |
| 布局 | 横排、竖排、换行排列、网格、叠放、可用宽度、容器、卡片、分栏、滚动区域、浮层、分隔线、空白 |
| 自绘 | 画布、自定义绘制 |

每个组件的实时效果、代码和选项见 [cpui.io/zh-cn/components](https://cpui.io/zh-cn/components/)。在桌面上可运行 `catalog` 示例查看。

内置图标可在 [cpui.io/zh-cn/icons](https://cpui.io/zh-cn/icons/) 浏览。图标也作为独立的 [`cpui-icons`](crates/cpui-icons) 发布：该 crate 没有任何依赖，以几何数据或 SVG 提供每个图标，可用于任何渲染器。

## 文档

完整文档发布在 [cpui.io](https://cpui.io/zh-cn/)。

指南：

- [入门指南](https://cpui.io/zh-cn/guides/guide/)
- [布局](https://cpui.io/zh-cn/guides/layout/)
- [主题](https://cpui.io/zh-cn/guides/theming/)
- [国际化](https://cpui.io/zh-cn/guides/i18n/)
- [自定义组件](https://cpui.io/zh-cn/guides/widgets/)
- [打包与分发](https://cpui.io/zh-cn/guides/distribution/)

项目：

- [设计](https://cpui.io/zh-cn/guides/design/)：目标、帧模型和接口原则
- [性能](https://cpui.io/zh-cn/guides/performance/)：性能预算与对比
- [路线图](https://cpui.io/zh-cn/guides/roadmap/)：平台支持情况和后续计划
- [版本策略](https://cpui.io/zh-cn/guides/versioning/)：兼容性承诺
- [版本日志](CHANGELOG.md)

## 示例

```bash
cargo run --release -p cpui --example hello    # 文字、按钮、复选框和输入框
cargo run --release -p cpui --example gallery  # 全部组件，随宽度调整布局
cargo run --release -p cpui --example catalog  # 组件目录，每个组件一行
cargo run --release -p cpui --example list     # 十万行的虚拟列表
cargo run --release -p cpui --example canvas   # 画布动画
cargo run --release -p cpui --example icons    # 全部内置图标，可搜索
cargo run --release -p cpui --example theme    # 外观、强调色、字号、圆角和密度
cargo run --release -p cpui --example windows  # 多个窗口共用一个应用
```

## 平台

| 平台 | 最低版本 | 状态 |
|---|---|---|
| macOS | 13 | 已验证 |
| Windows | 10 | 已验证 |
| Linux | glibc 2.28 | 已验证 |
| iOS | 16 | 实验性；已在模拟器中验证 |
| Android | 8（API 26） | 实验性；已在模拟器中验证 |

详见[路线图](https://cpui.io/zh-cn/guides/roadmap/)。

## 参与

欢迎贡献。[`CONTRIBUTING.zh-CN.md`](.github/CONTRIBUTING.zh-CN.md) 介绍开发环境、必需的检查和各项约定。所有参与者须遵守[行为准则](.github/CODE_OF_CONDUCT.md)。安全问题请按 [`SECURITY.md`](.github/SECURITY.md) 报告。

## 鸣谢

CPUI 的诞生离不开以下项目：

- [GPUI](https://www.gpui.rs)
- [shadcn/ui](https://ui.shadcn.com)
- [SwiftUI](https://developer.apple.com/swiftui/)
- [Tailwind CSS](https://tailwindcss.com)
- [swash](https://github.com/dfrg/swash)、[winit](https://github.com/rust-windowing/winit)、[softbuffer](https://github.com/rust-windowing/softbuffer) 和 [AccessKit](https://accesskit.dev)。

## 友链

- [Winc](https://winc.si)
- [DEEIX AI](https://deeix.com)
- [LINUX DO](https://linux.do)

## 许可

采用 [Apache License 2.0](LICENSE) 许可。渲染层拆分自 [Winc](https://github.com/DEEIX-AI/Winc)，见 [`NOTICE`](NOTICE)。
