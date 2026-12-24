import { z } from "zod"
import { MENU_CATEGORIES, MENU_SORTS } from "../_constants/menu-options.ts"

export const PRODUCTION_TABS = ["prioritas", "menu", "penjualan", "bobot"] as const

export type ProductionTab = (typeof PRODUCTION_TABS)[number]

export const DEFAULT_TAB: ProductionTab = "prioritas"

export const TAB_ITEMS: readonly { id: ProductionTab; label: string }[] = [
	{ id: "prioritas", label: "Prioritas besok" },
	{ id: "menu", label: "Menu" },
	{ id: "penjualan", label: "Penjualan" },
	{ id: "bobot", label: "Bobot" },
]

export function asTab(value: string): ProductionTab {
	return PRODUCTION_TABS.find((tab) => tab === value) ?? DEFAULT_TAB
}

export const productionSearchSchema = z.object({
	tab: z.enum(PRODUCTION_TABS).optional().catch(undefined),
	q: z.string().trim().min(2).max(100).optional().catch(undefined),
	kategori: z.enum(MENU_CATEGORIES).optional().catch(undefined),
	urut: z.enum(MENU_SORTS).optional().catch(undefined),
	halaman: z.number().int().min(1).max(10_000).optional().catch(undefined),
})

export type ProductionSearch = z.infer<typeof productionSearchSchema>
