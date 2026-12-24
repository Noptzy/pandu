import type { ApprovalView } from "./approval-queries.ts"
import type { AreaProfile } from "./area-types.ts"

const AREAS_ROOT = ["areas"] as const
const MAP_ROOT = ["map"] as const
const APPROVALS_ROOT = ["approvals"] as const
const CONVERSATIONS_ROOT = ["conversations"] as const
const WATCHLIST_ROOT = ["watchlist"] as const
const MENU_ROOT = ["menu"] as const
const SALES_ROOT = ["sales"] as const
const PRODUCTION_ROOT = ["production"] as const

export const queryKeys = {
	menu: {
		all: MENU_ROOT,
		list: (query: object) => [...MENU_ROOT, "list", query] as const,
		options: [...MENU_ROOT, "options"] as const,
		save: [...MENU_ROOT, "save"] as const,
		remove: [...MENU_ROOT, "remove"] as const,
	},
	sales: {
		all: SALES_ROOT,
		list: (query: object) => [...SALES_ROOT, "list", query] as const,
		duplicates: [...SALES_ROOT, "duplicates"] as const,
		create: [...SALES_ROOT, "create"] as const,
		preview: [...SALES_ROOT, "import-preview"] as const,
		commit: [...SALES_ROOT, "import-commit"] as const,
		requestRemoval: [...SALES_ROOT, "request-removal"] as const,
	},
	production: {
		all: PRODUCTION_ROOT,
		priority: [...PRODUCTION_ROOT, "priority"] as const,
		weights: [...PRODUCTION_ROOT, "weights"] as const,
		saveWeights: [...PRODUCTION_ROOT, "save-weights"] as const,
		requestPlan: [...PRODUCTION_ROOT, "request-plan"] as const,
	},
	areas: {
		all: AREAS_ROOT,
		lists: () => [...AREAS_ROOT, "list"] as const,
		list: (profile: AreaProfile) => [...AREAS_ROOT, "list", profile] as const,
		details: () => [...AREAS_ROOT, "detail"] as const,
		detail: (id: number, profile: AreaProfile) => [...AREAS_ROOT, "detail", profile, id] as const,
		compare: (ids: readonly number[], profile: AreaProfile) =>
			[...AREAS_ROOT, "compare", profile, [...ids]] as const,
	},
	map: {
		all: MAP_ROOT,
		points: [...MAP_ROOT, "points"] as const,
		areas: [...MAP_ROOT, "areas"] as const,
	},
	approvals: {
		all: APPROVALS_ROOT,
		list: (status: ApprovalView) => [...APPROVALS_ROOT, "list", status] as const,
		decide: [...APPROVALS_ROOT, "decide"] as const,
		approveNow: [...APPROVALS_ROOT, "approve-now"] as const,
	},
	conversations: {
		all: CONVERSATIONS_ROOT,
		list: [...CONVERSATIONS_ROOT, "list"] as const,
		detail: (id: string) => [...CONVERSATIONS_ROOT, "detail", id] as const,
	},
	watchlist: {
		all: WATCHLIST_ROOT,
		list: [...WATCHLIST_ROOT, "list"] as const,
	},
}
