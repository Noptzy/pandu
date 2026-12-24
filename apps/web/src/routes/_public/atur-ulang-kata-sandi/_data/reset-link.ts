import { redirect } from "@tanstack/react-router"
import { openResetLink } from "../_stores/reset-store.ts"

const TOKEN_PARAM = "token"

export type ResetLink = { found: false } | { found: true; token: string | null }

export function readResetLink(hash: string, searchStr: string): ResetLink {
	for (const source of [hash, searchStr]) {
		const token = new URLSearchParams(source).get(TOKEN_PARAM)
		if (token !== null) return { found: true, token: token.trim() || null }
	}
	return { found: false }
}

export function captureResetLink(location: { hash: string; searchStr: string }): void {
	const link = readResetLink(location.hash, location.searchStr)
	if (!link.found) return
	openResetLink(link.token)
	throw redirect({ to: "/atur-ulang-kata-sandi", replace: true, search: {}, hash: "" })
}
