import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import {
	createMemoryHistory,
	createRootRoute,
	createRouter,
	RouterProvider,
} from "@tanstack/react-router"
import { render } from "@testing-library/react"
import { createAppRouter } from "@web/router"
import type { ReactNode } from "react"
import { vi } from "vitest"

function stubWindowScroll() {
	vi.spyOn(window, "scrollTo").mockImplementation(() => undefined)
}

export function renderAt(url: string) {
	stubWindowScroll()
	const history = createMemoryHistory({ initialEntries: [url] })
	const { router, queryClient } = createAppRouter(history)
	render(
		<QueryClientProvider client={queryClient}>
			<RouterProvider router={router} />
		</QueryClientProvider>,
	)
	return router
}

export function renderInRouter(node: ReactNode, queryClient = new QueryClient(), url = "/") {
	stubWindowScroll()
	const rootRoute = createRootRoute({ component: () => node })
	const router = createRouter({
		routeTree: rootRoute,
		history: createMemoryHistory({ initialEntries: [url] }),
	})
	render(
		<QueryClientProvider client={queryClient}>
			<RouterProvider router={router} />
		</QueryClientProvider>,
	)
	return router
}
