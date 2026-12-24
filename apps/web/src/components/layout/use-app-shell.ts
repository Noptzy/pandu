import { useRouterState } from "@tanstack/react-router"
import { useEffect } from "react"
import { activeNavItem } from "./active-nav-key.ts"
import { DOCUMENT_TITLE_SUFFIX, NAV_ITEMS, type NavItem, type NavKey } from "./nav-items.ts"

export type AppShellView = {
	items: readonly NavItem[]
	activeKey: NavKey | null
	title: string | null
}

export function useAppShell(): AppShellView {
	const pathname = useRouterState({ select: (state) => state.location.pathname })
	const active = activeNavItem(pathname)
	const title = active && `${active.label} · ${DOCUMENT_TITLE_SUFFIX}`

	useEffect(() => {
		if (!title) return
		const previous = document.title
		document.title = title
		return () => {
			document.title = previous
		}
	}, [title])

	return { items: NAV_ITEMS, activeKey: active?.key ?? null, title: active?.label ?? null }
}
