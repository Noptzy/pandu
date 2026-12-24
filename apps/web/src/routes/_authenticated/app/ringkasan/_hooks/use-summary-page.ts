import { useQuery } from "@tanstack/react-query"
import { approvalListQueryOptions } from "@web/libs/api"
import { businessQueryOptions } from "@web/libs/auth"
import { useRef } from "react"
import { SUMMARY_COPY } from "../_constants/summary-copy.ts"
import { todayLabel } from "../_data/dates.ts"

export function useSummaryPage() {
	const business = useQuery(businessQueryOptions())
	const pending = useQuery(approvalListQueryOptions("pending"))
	const areasRef = useRef<HTMLHeadingElement>(null)
	return {
		name: business.data?.name ?? SUMMARY_COPY.fallbackName,
		today: todayLabel(new Date()),
		approval: pending.data?.at(0) ?? null,
		areasRef,
		focusAreas: () => areasRef.current?.focus(),
	}
}
