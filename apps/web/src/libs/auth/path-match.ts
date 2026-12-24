function decoded(pathname: string): string {
	try {
		return decodeURIComponent(pathname)
	} catch {
		return pathname
	}
}

export function normalizePath(pathname: string): string {
	const lower = decoded(pathname).toLowerCase()
	return lower.replace(/\/+$/, "") || "/"
}

export function isPath(pathname: string, target: string): boolean {
	return normalizePath(pathname) === target
}

export function isUnder(pathname: string, prefix: string): boolean {
	const path = normalizePath(pathname)
	return path === prefix || path.startsWith(`${prefix}/`)
}
