import { useEffect, useRef, useState } from "react"
import {
	ALL_CATEGORIES,
	DEFAULT_MENU_SORT,
	MENU_CATEGORIES,
	MENU_SORTS,
} from "../_constants/menu-options.ts"
import { useProductionSearch } from "./use-production-search.ts"

export const SEARCH_DELAY_MS = 250
const MIN_TERM = 2
const MAX_TERM = 100

export function useMenuFilters() {
	const { search, patch } = useProductionSearch()
	const [text, setText] = useState(search.q ?? "")
	const timer = useRef<ReturnType<typeof setTimeout>>(undefined)
	useEffect(() => () => clearTimeout(timer.current), [])
	const changeText = (value: string) => {
		setText(value)
		clearTimeout(timer.current)
		timer.current = setTimeout(() => {
			const term = value.trim().slice(0, MAX_TERM)
			void patch({ q: term.length >= MIN_TERM ? term : undefined, halaman: undefined })
		}, SEARCH_DELAY_MS)
	}
	return {
		text,
		changeText,
		category: search.kategori ?? ALL_CATEGORIES,
		changeCategory: (id: string) => {
			const kategori = MENU_CATEGORIES.find((entry) => entry === id)
			void patch({ kategori, halaman: undefined })
		},
		sort: search.urut ?? DEFAULT_MENU_SORT,
		changeSort: (id: string) => {
			const urut = MENU_SORTS.find((entry) => entry === id && entry !== DEFAULT_MENU_SORT)
			void patch({ urut, halaman: undefined })
		},
		clear: () => {
			clearTimeout(timer.current)
			setText("")
			void patch({ q: undefined, kategori: undefined, halaman: undefined })
		},
	}
}

export type MenuFilters = ReturnType<typeof useMenuFilters>
