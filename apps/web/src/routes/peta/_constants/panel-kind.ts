export const PANEL_KIND = {
	empty: "empty",
	missing: "missing",
	detail: "detail",
	compare: "compare",
} as const

export type PanelKind = (typeof PANEL_KIND)[keyof typeof PANEL_KIND]
