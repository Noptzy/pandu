import { useSyncExternalStore } from "react"

type Search = Record<string, unknown>
type Navigation = { search: Search | ((previous: Search) => Search) }

let current: Search = {}
const listeners = new Set<() => void>()

function subscribe(listener: () => void) {
	listeners.add(listener)
	return () => listeners.delete(listener)
}

function navigate(options: Navigation): Promise<void> {
	const next = typeof options.search === "function" ? options.search(current) : options.search
	current = Object.fromEntries(Object.entries(next).filter(([, value]) => value !== undefined))
	for (const listener of listeners) listener()
	return Promise.resolve()
}

export function resetSearch(search: Search = {}): void {
	current = search
}

export function searchNow(): Search {
	return current
}

export function withSearchRoute<T extends object>(original: T): T {
	return {
		...original,
		getRouteApi: () => ({
			useSearch: () => useSyncExternalStore(subscribe, () => current),
			useNavigate: () => navigate,
		}),
	}
}
