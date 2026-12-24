import { createFileRoute, Outlet } from "@tanstack/react-router"
import { dropOwnerData, requireSession, useActivityPing } from "@web/libs/auth"
import type { ReactElement } from "react"

export const Route = createFileRoute("/_authenticated")({
	beforeLoad: ({ context, location }) => requireSession(context.queryClient, location),
	onLeave: ({ context }) => dropOwnerData(context.queryClient),
	component: AuthenticatedLayout,
})

function AuthenticatedLayout(): ReactElement {
	useActivityPing()
	return <Outlet />
}
