# `glow-mobile-ffi` — 移动端伴侣内核与跨端集成指南

`crates/mobile-ffi` 将 `glow-core` 的本地 SQLite + FTS5 书库、112 词条离线文学词典、通勤听书分段、每日跨时空重逢明信片小组件、健康诊断以及零知识端到端加密（`PBKDF2-HMAC-SHA256` 150,000 轮 + `AES-256-GCM`）三向同步能力封装为零额外外部依赖、panic-safe 的 C-ABI 动态/静态库（`rlib` / `cdylib` / `staticlib`）。

## 目录结构

- `include/glow_mobile.h`：C11 / C++ 兼容头文件（15 个 `glow_mobile_*` 接口）。
- `bindings/swift/module.modulemap` & `bindings/swift/GlowMobileClient.swift`：iOS / iPadOS / WidgetKit 强类型 Swift 封装。
- `bindings/kotlin/GlowMobileClient.kt`：Android / Glance Widget 强类型 Kotlin（JNA）封装。
- `bindings/flutter/glow_mobile_ffi.dart`：Flutter 全平台 `dart:ffi` 强类型封装。

## 内存与信封约定

- 所有返回 `char*` 的函数均返回 UTF-8 JSON 信封：
  - 成功：`{"ok": true, "data": <payload>}`
  - 失败：`{"ok": false, "error": "<message>"}`
- 所有 Rust 侧 panic 均在 FFI 边界通过 `catch_unwind` 拦截并转换为 `{"ok": false, ...}`，绝不跨 C-ABI 栈展开。
- 调用方必须对每个非空返回字符串调用 `glow_mobile_free_string(ptr)`，并在退出时调用 `glow_mobile_close(handle)`；上方 Swift / Kotlin / Flutter 封装均已自动处理释放。

---

## 1. iOS / iPadOS（Swift + XCFramework）

### 编译静态库并打包 `GlowMobileFFI.xcframework`

```bash
rustup target add aarch64-apple-ios aarch64-apple-ios-sim

cargo build --release --locked -p glow-mobile-ffi --target aarch64-apple-ios
cargo build --release --locked -p glow-mobile-ffi --target aarch64-apple-ios-sim

mkdir -p target/ios-headers
cp crates/mobile-ffi/include/glow_mobile.h target/ios-headers/
cp crates/mobile-ffi/bindings/swift/module.modulemap target/ios-headers/

xcodebuild -create-xcframework \
  -library target/aarch64-apple-ios/release/libglow_mobile_ffi.a -headers target/ios-headers \
  -library target/aarch64-apple-ios-sim/release/libglow_mobile_ffi.a -headers target/ios-headers \
  -output dist/GlowMobileFFI.xcframework
```

### Swift 调用示例

将 `dist/GlowMobileFFI.xcframework` 与 `bindings/swift/GlowMobileClient.swift` 拖入 Xcode 工程（如需与 WidgetKit 共享数据，将 `dataDir` 指向 App Group 目录）：

```swift
let client = try GlowMobileClient(dataDir: appGroupContainerURL)
let books = try client.listBooks()
let postcard = try client.dailyRediscovery()
let footnote = try GlowMobileClient.lookupFootnote(selection: "palimpsest")
let report = try client.mergeE2eeSnapshot(envelopeJson: remoteJson, passphrase: recoveryKey)
```

---

## 2. Android（Kotlin + `cargo-ndk` + JNA）

### 编译多架构 `.so` 到 `jniLibs/`

```bash
cargo install cargo-ndk
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android

cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 \
  -o android-companion/app/src/main/jniLibs \
  build --release --locked -p glow-mobile-ffi
```

在 Android `app/build.gradle.kts` 中加入 JNA 依赖，并将 `bindings/kotlin/GlowMobileClient.kt` 放入 `src/main/java/studio/glowreading/mobile/`：

```kotlin
dependencies {
    implementation("net.java.dev.jna:jna:5.15.0@aar")
}
```

### Kotlin 调用示例

```kotlin
GlowMobileClient(context.filesDir.resolve("glow").absolutePath).use { client ->
    val books = client.listBooks()
    val tts = client.ttsSegments(books.first().id, maxSegments = 20)
    val quote = client.dailyRediscovery()
    val merged = client.mergeE2eeSnapshot(remoteEnvelopeJson, recoveryKey)
}
```

---

## 3. Flutter（`dart:ffi`）

1. 在 `pubspec.yaml` 中添加官方 `ffi` 包：`ffi: ^2.1.3`。
2. 按上述步骤将 `libglow_mobile_ffi.so`（Android）或 `GlowMobileFFI.xcframework`（iOS）放入对应原生目录。
3. 复制 `bindings/flutter/glow_mobile_ffi.dart` 到 `lib/ffi/`：

```dart
final client = GlowMobileClient.open('${appDocDir.path}/glow');
final books = client.listBooks();
final footnote = GlowMobileClient.lookupFootnote('物哀');
final widgetQuote = client.dailyRediscovery();
client.dispose();
```

---

## 本地验证命令

```bash
# 运行端到端 Rust FFI 测试（离线词典 / 公版书 / TTS / FTS5 / 每日重逢 / E2EE 同步 / 健康诊断）
cargo test -p glow-mobile-ffi --locked

# 严格 C11 / C++17 头文件语法校验
cc -std=c11 -Wall -Wextra -Werror -fsyntax-only -x c crates/mobile-ffi/include/glow_mobile.h
c++ -std=c++17 -Wall -Wextra -Werror -fsyntax-only -x c++ crates/mobile-ffi/include/glow_mobile.h
```
