# 本地字体来源

- 字体：LXGW WenKai（霞鹜文楷）400。
- 上游：https://github.com/lxgw/LxgwWenKai
- 分发包：`@hanzi.pro/webfonts-lxgw-wenkai@0.1.0`（基于上游 v1.522 的 WOFF2 子集）。
- 许可：SIL Open Font License 1.1，完整文本见 `LICENSE.txt`。
- 使用方式：仅选取原型 HTML、JS 与内置原创短篇所需 Unicode 子集对应的 22 个 WOFF2 文件；`fonts.css` 保留原分包与 `unicode-range`。
- 没有运行时 CDN 请求，没有修改字形，没有将字体更名为其他家族。

正式产品若开放用户导入任意书籍，应打包完整字体或覆盖完整中文区间的分发，而不是直接使用本原型的用字子集。
