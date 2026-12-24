export const API_BASE = "/api"

export type UrlParams = {
	path?: Record<string, string | number>
	query?: Record<string, string | number | boolean | null | undefined>
}

const PATH_TOKEN = /\{(\w+)\}/g

export function buildUrl(path: string, params?: UrlParams): string {
	const resolved = path.replace(PATH_TOKEN, (_token, name: string) =>
		encodeURIComponent(String(params?.path?.[name] ?? "")),
	)
	const search = new URLSearchParams()
	for (const [key, value] of Object.entries(params?.query ?? {})) {
		if (value !== undefined && value !== null) search.append(key, String(value))
	}
	const query = search.toString()
	return query ? `${API_BASE}${resolved}?${query}` : `${API_BASE}${resolved}`
}
