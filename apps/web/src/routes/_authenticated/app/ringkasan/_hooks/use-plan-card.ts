import { useQuery } from "@tanstack/react-query"
import { priorityQueryOptions } from "@web/routes/_authenticated/app/produksi/_apis/production.ts"
import { useTakePlan } from "@web/routes/_authenticated/app/produksi/_hooks/use-take-plan.ts"
import { planPrompt, toPlanCard } from "../_data/plan-card.ts"

export function usePlanCard() {
	const priority = useQuery(priorityQueryOptions())
	const plan = useTakePlan()
	const data = priority.data
	const prompt = data ? planPrompt(data) : null
	return {
		isLoading: priority.isPending,
		hasFailed: priority.isError && !data,
		isRetrying: priority.isFetching,
		retry: () => void priority.refetch(),
		prompt,
		card: data && !prompt ? toPlanCard(data) : null,
		isUsed: plan.isUsed,
		isSending: plan.isSending,
		use: () => plan.take(),
	}
}
