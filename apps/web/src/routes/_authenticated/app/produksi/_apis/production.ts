import { queryOptions, useMutation, useQueryClient } from "@tanstack/react-query"
import { api, queryKeys, shouldRetry, unwrap, useRequestKey } from "@web/libs/api"
import type { components } from "@web/libs/api/schema.d.ts"

export type Priority = components["schemas"]["PriorityResponse"]
export type PriorityItem = components["schemas"]["PriorityItemResponse"]
export type WeightsPayload = components["schemas"]["SetWeightsRequest"]
export type SavedWeights = components["schemas"]["WeightsResponse"]

export function priorityQueryOptions() {
	return queryOptions({
		queryKey: queryKeys.production.priority,
		queryFn: async ({ signal }) => unwrap(await api.GET("/production/priority", { signal })),
		retry: shouldRetry,
	})
}

export function weightsQueryOptions() {
	return queryOptions({
		queryKey: queryKeys.production.weights,
		queryFn: async ({ signal }) => unwrap(await api.GET("/production/weights", { signal })),
		retry: shouldRetry,
	})
}

export function useSaveWeights() {
	const client = useQueryClient()
	return useMutation({
		mutationKey: queryKeys.production.saveWeights,
		mutationFn: async (input: WeightsPayload) =>
			unwrap(await api.PUT("/production/weights", input)),
		onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.production.all }),
	})
}

export function useRequestPlan() {
	const client = useQueryClient()
	const requestKey = useRequestKey()
	return useMutation({
		mutationKey: queryKeys.production.requestPlan,
		mutationFn: async () =>
			unwrap(
				await requestKey.send((idempotencyKey) =>
					api.POST("/production/plan", undefined, { idempotencyKey }),
				),
			),
		onSuccess: () => client.invalidateQueries({ queryKey: queryKeys.approvals.all }),
	})
}
