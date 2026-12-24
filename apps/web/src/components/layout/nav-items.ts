import type { IconName } from "@web/components/ui"

export type NavKey = "chat" | "ringkasan" | "peta" | "produksi" | "pengaturan"

export type NavTarget =
	"/app/chat" | "/app/ringkasan" | "/app/peta" | "/app/produksi" | "/app/pengaturan"

export type NavItem = {
	readonly key: NavKey
	readonly label: string
	readonly icon: IconName
	readonly to: NavTarget
	readonly showsApprovals?: boolean
}

export const NAV_ITEMS: readonly NavItem[] = [
	{ key: "chat", label: "Chat", icon: "chat", to: "/app/chat", showsApprovals: true },
	{ key: "ringkasan", label: "Ringkasan", icon: "home", to: "/app/ringkasan" },
	{ key: "peta", label: "Peta", icon: "map", to: "/app/peta" },
	{ key: "produksi", label: "Produksi", icon: "pot", to: "/app/produksi" },
]

export const SETTINGS_ITEM: NavItem = {
	key: "pengaturan",
	label: "Pengaturan",
	icon: "gear",
	to: "/app/pengaturan",
}

export const DOCUMENT_TITLE_SUFFIX = "PANDU"
