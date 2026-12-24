import { createRootRouteWithContext, Outlet } from "@tanstack/react-router"
import { AppToasts } from "@web/components/ui"
import type { RouterContext } from "@web/router-context"
import type { ReactElement } from "react"
import { ErrorPage, NotFoundPage, OfflineBanner } from "./_components"

export const Route = createRootRouteWithContext<RouterContext>()({
	component: RootLayout,
	notFoundComponent: NotFoundPage,
	errorComponent: ErrorPage,
})

function RootLayout(): ReactElement {
	return (
		<>
			<Outlet />
			<AppToasts />
			<OfflineBanner />
		</>
	)
}
