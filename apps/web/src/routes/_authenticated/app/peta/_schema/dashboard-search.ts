import { z } from "zod"

export const DASHBOARD_TABS = ["rincian", "incaran", "banding"] as const

export type DashboardTab = (typeof DASHBOARD_TABS)[number]

export const DASHBOARD_PROFILES = ["kopi", "makan"] as const

export const dashboardSearchSchema = z.object({
	area: z.number().int().nonnegative().optional().catch(undefined),
	mode: z.enum(DASHBOARD_PROFILES).optional().catch(undefined),
	tab: z.enum(DASHBOARD_TABS).optional().catch(undefined),
})

export type DashboardSearch = z.infer<typeof dashboardSearchSchema>
