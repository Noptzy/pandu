import { vi } from "vitest"

export const routeApiState: {
	search: Record<string, unknown>
	navigate: ReturnType<typeof vi.fn>
} = { search: {}, navigate: vi.fn() }

export function resetRouteApi(search: Record<string, unknown> = {}): void {
	routeApiState.search = search
	routeApiState.navigate = vi.fn()
}

export function withRouteApi<T extends object>(original: T): T {
	return {
		...original,
		getRouteApi: () => ({
			useSearch: () => routeApiState.search,
			useNavigate: () => routeApiState.navigate,
		}),
	}
}
