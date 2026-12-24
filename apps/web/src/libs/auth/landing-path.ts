import type { SessionData } from "@web/libs/api"

export const HOME_PATH = "/app/chat"
export const WELCOME_PATH = "/sambutan"
export const LOGIN_PATH = "/masuk"

export function landingPath(session: SessionData, redirect: string | null): string {
	if (!session.onboarded) return WELCOME_PATH
	return redirect ?? HOME_PATH
}
