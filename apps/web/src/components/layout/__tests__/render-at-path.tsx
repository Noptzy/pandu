import {
	createMemoryHistory,
	createRootRoute,
	createRoute,
	createRouter,
	Outlet,
	RouterProvider,
} from "@tanstack/react-router"
import { render } from "@testing-library/react"
import type { ReactNode } from "react"
import { vi } from "vitest"

export function renderAtPath(node: ReactNode, url: string) {
	vi.spyOn(window, "scrollTo").mockImplementation(() => undefined)
	const rootRoute = createRootRoute({ component: Outlet })
	const pageRoute = createRoute({
		getParentRoute: () => rootRoute,
		path: "$",
		component: () => node,
	})
	const router = createRouter({
		routeTree: rootRoute.addChildren([pageRoute]),
		history: createMemoryHistory({ initialEntries: [url] }),
	})
	render(<RouterProvider router={router} />)
	return router
}

export function stubViewport(width: number) {
	vi.stubGlobal(
		"matchMedia",
		vi.fn((query: string) => {
			const max = /max-width:\s*(\d+)px/.exec(query)
			return {
				matches: max ? width <= Number(max[1]) : false,
				media: query,
				addEventListener: () => undefined,
				removeEventListener: () => undefined,
			}
		}),
	)
}
