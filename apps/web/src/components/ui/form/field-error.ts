function messageOf(error: unknown): string | undefined {
	if (typeof error === "string") return error || undefined
	if (typeof error === "object" && error !== null && "message" in error) {
		const { message } = error
		return typeof message === "string" && message ? message : undefined
	}
	return undefined
}

export function fieldErrorMessage(errors: readonly unknown[]): string | undefined {
	for (const error of errors) {
		const message = messageOf(error)
		if (message) return message
	}
	return undefined
}
