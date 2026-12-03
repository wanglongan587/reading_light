// GENERATED FILE — DO NOT EDIT
// Source: crates/core/src/bridge.rs

export type ReaderMode = "scrolled" | "paginated";

export type EdgePosition = "top" | "bottom" | "none";

export type ZenAction = "exit_focus" | "toc" | "typography" | "prev" | "next" | "search";

export type BridgeTheme = { id?: string, paper: string, text: string, accent: string, font: string, font_size: number, line_height: number, width: number, font_url?: string, reduced_motion: boolean, warm_filter?: boolean, locale?: string, focus_mode?: boolean, book_title?: string, };

export type BridgeHighlight = { id: string, cfi: string, text?: string, color?: string, };

export type TocEntry = { label: string, href: string, };

export type SearchHit = { cfi: string, excerpt: string, chapter: string, };

export type BridgeCommand = { "kind": "open", url: string, cfi?: string, highlights?: Array<BridgeHighlight>, theme: BridgeTheme, mode?: ReaderMode, } | { "kind": "configure", theme?: BridgeTheme, mode?: ReaderMode, } | { "kind": "locate", cfi?: string, href?: string, } | { "kind": "prev", } | { "kind": "next", } | { "kind": "restore", } | { "kind": "search", query: string, search_id?: number, } | { "kind": "highlight", highlight: BridgeHighlight, } | { "kind": "unhighlight", cfi: string, } | { "kind": "tts_highlight", text: string, chapter?: string, } | { "kind": "tts_clear", };

export type BridgeCommandEnvelope = { version: number, session: string, request_id: number, } & ({ "kind": "open", url: string, cfi?: string, highlights?: Array<BridgeHighlight>, theme: BridgeTheme, mode?: ReaderMode, } | { "kind": "configure", theme?: BridgeTheme, mode?: ReaderMode, } | { "kind": "locate", cfi?: string, href?: string, } | { "kind": "prev", } | { "kind": "next", } | { "kind": "restore", } | { "kind": "search", query: string, search_id?: number, } | { "kind": "highlight", highlight: BridgeHighlight, } | { "kind": "unhighlight", cfi: string, } | { "kind": "tts_highlight", text: string, chapter?: string, } | { "kind": "tts_clear", });

export type BridgeEvent = { "kind": "ready", } | { "kind": "opened", } | { "kind": "selection", text: string, cfi: string, } | { "kind": "echo", text: string, cfi: string, } | { "kind": "footnote", text: string, cfi?: string, } | { "kind": "highlight", text: string, cfi: string, color?: string, open_note: boolean, } | { "kind": "copy", text: string, cfi?: string, } | { "kind": "edge", text: EdgePosition, } | { "kind": "palette", } | { "kind": "location", cfi: string, chapter: string, progress?: number, } | { "kind": "toc", entries: Array<TocEntry>, } | { "kind": "search", text?: string, results: Array<SearchHit>, search_id?: number, cancelled: boolean, } | { "kind": "error", text: string, } | { "kind": "zen_action", action: ZenAction, } | { "kind": "escape", };

export type BridgeEventEnvelope = { version: number, session: string, request_id: number, } & ({ "kind": "ready", } | { "kind": "opened", } | { "kind": "selection", text: string, cfi: string, } | { "kind": "echo", text: string, cfi: string, } | { "kind": "footnote", text: string, cfi?: string, } | { "kind": "highlight", text: string, cfi: string, color?: string, open_note: boolean, } | { "kind": "copy", text: string, cfi?: string, } | { "kind": "edge", text: EdgePosition, } | { "kind": "palette", } | { "kind": "location", cfi: string, chapter: string, progress?: number, } | { "kind": "toc", entries: Array<TocEntry>, } | { "kind": "search", text?: string, results: Array<SearchHit>, search_id?: number, cancelled: boolean, } | { "kind": "error", text: string, } | { "kind": "zen_action", action: ZenAction, } | { "kind": "escape", });
