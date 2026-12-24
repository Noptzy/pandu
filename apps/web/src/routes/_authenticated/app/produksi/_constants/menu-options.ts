import type { IconName } from "@web/components/ui"

export const MENU_CATEGORIES = ["minuman", "makanan", "camilan", "lainnya"] as const
export const MENU_UNITS = ["porsi", "gelas", "pcs"] as const

export type MenuCategory = (typeof MENU_CATEGORIES)[number]
export type MenuUnit = (typeof MENU_UNITS)[number]

export const CATEGORY_LABELS: Record<MenuCategory, string> = {
	minuman: "Minuman",
	makanan: "Makanan",
	camilan: "Camilan",
	lainnya: "Lainnya",
}

export const UNIT_LABELS: Record<MenuUnit, string> = { porsi: "Porsi", gelas: "Gelas", pcs: "Pcs" }

export const CATEGORY_ICONS: Record<MenuCategory, IconName> = {
	minuman: "cup",
	makanan: "bowl",
	camilan: "cookie",
	lainnya: "pot",
}

const UNIT_ICONS: Record<MenuUnit, IconName> = { porsi: "bowl", gelas: "cup", pcs: "cookie" }

export function asCategory(value: string): MenuCategory {
	return MENU_CATEGORIES.find((entry) => entry === value) ?? "lainnya"
}

export function asUnit(value: string): MenuUnit {
	return MENU_UNITS.find((entry) => entry === value) ?? "porsi"
}

export function unitIcon(value: string): IconName {
	return UNIT_ICONS[asUnit(value)]
}

export const ALL_CATEGORIES = "semua"

export const CATEGORY_FILTERS = [
	{ id: ALL_CATEGORIES, label: "Semua" },
	...MENU_CATEGORIES.map((id) => ({ id, label: CATEGORY_LABELS[id] })),
]

export const MENU_SORTS = ["laku", "margin", "nama"] as const
export type MenuSort = (typeof MENU_SORTS)[number]
export const DEFAULT_MENU_SORT: MenuSort = "laku"

export const SORT_OPTIONS: readonly { id: MenuSort; label: string }[] = [
	{ id: "laku", label: "Paling laku" },
	{ id: "margin", label: "Margin terbesar" },
	{ id: "nama", label: "Nama A sampai Z" },
]
