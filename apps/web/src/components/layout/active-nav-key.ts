import { NAV_ITEMS, type NavItem, type NavKey, SETTINGS_ITEM } from "./nav-items.ts"

const ALL_ITEMS: readonly NavItem[] = [...NAV_ITEMS, SETTINGS_ITEM]

function withoutTrailingSlash(pathname: string): string {
	return pathname.length > 1 ? pathname.replace(/\/+$/, "") : pathname
}

export function activeNavItem(pathname: string): NavItem | null {
	const path = withoutTrailingSlash(pathname).toLowerCase()
	return ALL_ITEMS.find((item) => path === item.to || path.startsWith(`${item.to}/`)) ?? null
}

export function activeNavKey(pathname: string): NavKey | null {
	return activeNavItem(pathname)?.key ?? null
}
