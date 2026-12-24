import { type QueryClient, useMutation, useQueryClient } from "@tanstack/react-query"
import { api, queryKeys, unwrap, type WatchlistItem, type WatchlistProfile } from "@web/libs/api"

export type SaveAreaInput = {
	areaId: number
	areaName: string
	profile: WatchlistProfile
	note: string
}

export type RemoveAreaInput = { id: string; areaName: string }

const SAVE_KEY = [...queryKeys.watchlist.all, "save"] as const
const REMOVE_KEY = [...queryKeys.watchlist.all, "remove"] as const

function refreshWatchlist(client: QueryClient) {
	return client.invalidateQueries({ queryKey: queryKeys.watchlist.all })
}

export function useSaveWatchlist(feedback: {
	onSaved: (item: WatchlistItem) => void
	onFailed: (error: unknown, input: SaveAreaInput) => void
}) {
	const client = useQueryClient()
	return useMutation({
		mutationKey: SAVE_KEY,
		mutationFn: async ({ areaId, profile, note }: SaveAreaInput) =>
			unwrap(await api.POST("/watchlist", { areaId, profile, note })),
		onSuccess: (item) => feedback.onSaved(item),
		onError: (error, input) => feedback.onFailed(error, input),
		onSettled: () => refreshWatchlist(client),
	})
}

export function useRemoveWatchlist(feedback: {
	onRemoved: (input: RemoveAreaInput) => void
	onFailed: (error: unknown, input: RemoveAreaInput) => void
}) {
	const client = useQueryClient()
	return useMutation({
		mutationKey: REMOVE_KEY,
		mutationFn: async ({ id }: RemoveAreaInput) => {
			const result = await api.DELETE("/watchlist/{id}", undefined, { params: { path: { id } } })
			if (result.error) throw result.error
		},
		onSuccess: (_data, input) => feedback.onRemoved(input),
		onError: (error, input) => feedback.onFailed(error, input),
		onSettled: () => refreshWatchlist(client),
	})
}
