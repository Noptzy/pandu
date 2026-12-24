import { createFileRoute, Outlet } from "@tanstack/react-router"
import { AppShell } from "@web/components/layout"
import type { ReactElement } from "react"
import { useAppLayout } from "./app/_hooks/use-app-layout.ts"

function AppLayout(): ReactElement {
	const layout = useAppLayout()
	return (
		<AppShell {...layout}>
			<Outlet />
		</AppShell>
	)
}

export const Route = createFileRoute("/_authenticated/app")({
	component: AppLayout,
})
