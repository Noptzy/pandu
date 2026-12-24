import type { QueryClient } from "@tanstack/react-query"
import { redirect } from "@tanstack/react-router"
import type { SessionData } from "@web/libs/api"
import { HOME_PATH, landingPath, WELCOME_PATH } from "./landing-path.ts"
import { isPath } from "./path-match.ts"
import { safeRedirect } from "./safe-redirect.ts"
import { sessionQueryOptions } from "./session-query.ts"
import { isRetakeHref } from "./welcome-retake.ts"

type GuardLocation = { pathname: string; href: string }

const OPEN_TO_SIGNED_IN = "/atur-ulang-kata-sandi"

export function allowsSignedIn(pathname: string): boolean {
	return isPath(pathname, OPEN_TO_SIGNED_IN)
}

export function readSession(queryClient: QueryClient): Promise<SessionData | null> {
	return queryClient.ensureQueryData(sessionQueryOptions())
}

export async function requireSession(
	queryClient: QueryClient,
	location: GuardLocation,
): Promise<SessionData> {
	const session = await readSession(queryClient)
	if (!session) {
		throw redirect({ to: "/masuk", search: { redirect: safeRedirect(location.href) ?? undefined } })
	}
	const onWelcome = isPath(location.pathname, WELCOME_PATH)
	if (!session.onboarded && !onWelcome) throw redirect({ to: WELCOME_PATH })
	if (session.onboarded && onWelcome && !isRetakeHref(location.href)) {
		throw redirect({ to: HOME_PATH })
	}
	return session
}

export async function redirectIfSignedIn(
	queryClient: QueryClient,
	requestedRedirect: unknown,
): Promise<void> {
	const session = await readSession(queryClient).catch(() => null)
	if (!session) return
	throw redirect({ href: landingPath(session, safeRedirect(requestedRedirect)) })
}
