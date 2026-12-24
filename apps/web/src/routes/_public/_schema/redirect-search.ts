import { safeRedirect } from "@web/libs/auth"

export type RedirectSearch = { redirect?: string }

export function validateRedirectSearch(search: Record<string, unknown>): RedirectSearch {
	return { redirect: safeRedirect(search.redirect) ?? undefined }
}
