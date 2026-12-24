import type { QueryClient } from "@tanstack/react-query"
import type { BusinessProfile, SessionData } from "@web/libs/api"
import { authKeys } from "./keys.ts"

export function markOnboarded(queryClient: QueryClient, business: BusinessProfile): void {
	queryClient.setQueryData<SessionData | null>(authKeys.session, (session) =>
		session
			? {
					...session,
					business: { id: business.id, name: business.name },
					onboarded: business.onboarded,
				}
			: session,
	)
}
