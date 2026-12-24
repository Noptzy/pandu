const readers = new Map<string, () => unknown>()
const drafts = new Map<string, unknown>()

export function watchDraft(name: string, read: () => unknown): () => void {
	readers.set(name, read)
	return () => {
		if (readers.get(name) === read) readers.delete(name)
	}
}

export function stashDrafts(userId: string | undefined): void {
	if (userId === undefined) return
	for (const [name, read] of readers) drafts.set(`${userId}:${name}`, read())
}

export function peekDraft<T>(userId: string | undefined, name: string): T | undefined {
	return drafts.get(`${userId}:${name}`) as T | undefined
}

export function dropDraft(userId: string | undefined, name: string): void {
	drafts.delete(`${userId}:${name}`)
}
