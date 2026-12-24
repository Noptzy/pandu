import { createFileRoute } from "@tanstack/react-router"
import { DashboardError } from "./_components/dashboard-error.tsx"
import { DashboardPage } from "./_components/dashboard-page.tsx"
import { DashboardSkeleton } from "./_components/dashboard-skeleton.tsx"
import { loadDashboardMap } from "./_data/dashboard-loader.ts"
import { dashboardSearchSchema } from "./_schema/dashboard-search.ts"

export const Route = createFileRoute("/_authenticated/app/peta/")({
	validateSearch: dashboardSearchSchema,
	loader: ({ context }) => loadDashboardMap(context.queryClient),
	pendingComponent: DashboardSkeleton,
	errorComponent: DashboardError,
	component: DashboardPage,
})
