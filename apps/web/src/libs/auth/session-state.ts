import type { QueryClient } from "@tanstack/react-query"
import type { SessionData } from "@web/libs/api"
import { authKeys, isSessionKey } from "./keys.ts"

const knownUsers = new WeakMap<QueryClient, string>()

export function knownUserId(queryClient: QueryClient): string | undefined {
	return knownUsers.get(queryClient)
}

export function rememberUser(queryClient: QueryClient, userId: string): void {
	knownUsers.set(queryClient, userId)
}

export function startSession(queryClient: QueryClient, session: SessionData): void {
	queryClient.clear()
	queryClient.setQueryData(authKeys.session, session)
	rememberUser(queryClient, session.user.id)
}

export function endSession(queryClient: QueryClient): void {
	queryClient.setQueryData(authKeys.session, null)
	queryClient.removeQueries({
		predicate: (query) => !isSessionKey(query.queryKey) && !query.isActive(),
	})
	queryClient.getMutationCache().clear()
	knownUsers.delete(queryClient)
}

export function dropOwnerData(queryClient: QueryClient): void {
	if (queryClient.getQueryData(authKeys.session) !== null) return
	queryClient.clear()
	queryClient.setQueryData(authKeys.session, null)
}

export function sessionUserId(queryClient: QueryClient): string | null {
	return queryClient.getQueryData<SessionData | null>(authKeys.session)?.user.id ?? null
}
