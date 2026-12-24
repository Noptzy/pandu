import type { QueryClient } from "@tanstack/react-query"
import { pushToast } from "@web/components/ui"
import { ApiError, type SessionData } from "@web/libs/api"
import { stashDrafts } from "./form-drafts.ts"
import { authKeys, isAuthKey } from "./keys.ts"
import { LOGIN_PATH, landingPath } from "./landing-path.ts"
import { isUnder } from "./path-match.ts"
import { safeRedirect } from "./safe-redirect.ts"
import { endSession, knownUserId, rememberUser, startSession } from "./session-state.ts"

const UNAUTHORIZED = 401

export const SESSION_EXPIRED_TOAST = {
	kind: "info",
	title: "Sesi kamu sudah habis",
	text: "Silakan masuk lagi, lalu kamu kembali ke halaman ini.",
} as const

export type ExpiryRouter = {
	location: () => { pathname: string; href: string }
	inApp: () => boolean
	toLogin: (redirect: string | undefined) => unknown
	reload: (path: string) => unknown
}

function isSessionData(value: unknown): value is SessionData {
	if (typeof value !== "object" || value === null || !("user" in value)) return false
	const { user } = value
	return typeof user === "object" && user !== null && "id" in user && typeof user.id === "string"
}

function parseSession(data: unknown): SessionData | null | undefined {
	if (data === null) return null
	return isSessionData(data) ? data : undefined
}

export function createSessionExpiry(queryClient: QueryClient, getRouter: () => ExpiryRouter) {
	let leaving = false

	function leave(): void {
		if (leaving) return
		const router = getRouter()
		const { pathname, href } = router.location()
		stashDrafts(knownUserId(queryClient))
		endSession(queryClient)
		if (isUnder(pathname, LOGIN_PATH)) return
		pushToast(SESSION_EXPIRED_TOAST)
		if (!router.inApp()) return
		leaving = true
		Promise.resolve(router.toLogin(safeRedirect(href) ?? undefined)).finally(() => {
			leaving = false
		})
	}

	function swap(session: SessionData): void {
		startSession(queryClient, session)
		getRouter().reload(landingPath(session, null))
	}

	function onError(error: unknown, key: readonly unknown[] | undefined): void {
		if (!(error instanceof ApiError) || error.status !== UNAUTHORIZED || isAuthKey(key)) return
		const session = queryClient.getQueryData(authKeys.session)
		if (session === null) return
		if (session === undefined && !getRouter().inApp()) return
		leave()
	}

	function onSessionFetched(data: unknown): void {
		const session = parseSession(data)
		if (session === undefined) return
		const known = knownUserId(queryClient)
		if (session === null) {
			if (known !== undefined || getRouter().inApp()) leave()
			return
		}
		if (known !== undefined && known !== session.user.id) swap(session)
		rememberUser(queryClient, session.user.id)
	}

	return { onError, onSessionFetched }
}
