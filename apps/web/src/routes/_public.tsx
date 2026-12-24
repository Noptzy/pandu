import { createFileRoute, Outlet } from "@tanstack/react-router"
import { allowsSignedIn, redirectIfSignedIn } from "@web/libs/auth"

export const Route = createFileRoute("/_public")({
	beforeLoad: ({ context, location }) => {
		if (allowsSignedIn(location.pathname)) return
		return redirectIfSignedIn(
			context.queryClient,
			new URLSearchParams(location.searchStr).get("redirect"),
		)
	},
	component: Outlet,
})
