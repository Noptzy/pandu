import { MutationCache, QueryCache, QueryClient } from "@tanstack/react-query"
import { createRouter, type RouterHistory } from "@tanstack/react-router"
import { createSessionExpiry, isSessionKey } from "@web/libs/auth"
import { routeTree } from "@web/route-tree.gen"
import { PendingPage } from "@web/routes/_components"

const APP_LAYOUT_ROUTE = "/_authenticated"

export function createAppRouter(history?: RouterHistory) {
	const queryClient = new QueryClient({
		queryCache: new QueryCache({
			onError: (error, query) => expiry.onError(error, query.queryKey),
			onSuccess: (data, query) => {
				if (isSessionKey(query.queryKey)) expiry.onSessionFetched(data)
			},
		}),
		mutationCache: new MutationCache({
			onError: (error, _variables, _onMutateResult, mutation) =>
				expiry.onError(error, mutation.options.mutationKey),
		}),
	})
	const router = createRouter({
		routeTree,
		history,
		context: { queryClient },
		defaultPreload: "intent",
		defaultPendingComponent: PendingPage,
		scrollRestoration: true,
	})
	const expiry = createSessionExpiry(queryClient, () => ({
		location: () => router.state.location,
		inApp: () => router.state.matches.some((match) => match.routeId === APP_LAYOUT_ROUTE),
		toLogin: (redirect) => router.navigate({ to: "/masuk", search: { redirect } }),
		reload: (href) => router.navigate({ href, reloadDocument: true }),
	}))
	return { router, queryClient }
}

declare module "@tanstack/react-router" {
	interface Register {
		router: ReturnType<typeof createAppRouter>["router"]
	}
}
