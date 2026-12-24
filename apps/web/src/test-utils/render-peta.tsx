import { QueryClientProvider } from "@tanstack/react-query"
import { createMemoryHistory, RouterProvider } from "@tanstack/react-router"
import { render } from "@testing-library/react"
import { createAppRouter } from "@web/router"
import { vi } from "vitest"

export function renderPeta(url = "/peta") {
	vi.spyOn(window, "scrollTo").mockImplementation(() => undefined)
	const history = createMemoryHistory({ initialEntries: [url] })
	const { router, queryClient } = createAppRouter(history)
	queryClient.setDefaultOptions({ queries: { retryDelay: 1 } })
	render(
		<QueryClientProvider client={queryClient}>
			<RouterProvider router={router} />
		</QueryClientProvider>,
	)
	return { router, queryClient }
}
