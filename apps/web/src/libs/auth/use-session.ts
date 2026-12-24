import { useQuery } from "@tanstack/react-query"
import { sessionQueryOptions } from "./session-query.ts"

export function useSession() {
	return useQuery(sessionQueryOptions())
}
