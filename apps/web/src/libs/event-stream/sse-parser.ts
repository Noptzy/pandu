export interface SseFrame {
	event: string
	data: string
	id: string | null
}

export interface SseParser {
	push(chunk: string): void
	finish(): boolean
}

const DEFAULT_EVENT = "message"
const LINE_END = /\r\n|\r|\n/g

export function createSseParser(onFrame: (frame: SseFrame) => void): SseParser {
	let buffer = ""
	let eventName = ""
	let dataLines: string[] = []
	let lastId: string | null = null

	const dispatch = () => {
		if (dataLines.length === 0) {
			eventName = ""
			return
		}
		const frame = { event: eventName || DEFAULT_EVENT, data: dataLines.join("\n"), id: lastId }
		eventName = ""
		dataLines = []
		onFrame(frame)
	}

	const handleLine = (line: string) => {
		if (line === "") return dispatch()
		if (line.startsWith(":")) return
		const colon = line.indexOf(":")
		const field = colon === -1 ? line : line.slice(0, colon)
		const raw = colon === -1 ? "" : line.slice(colon + 1)
		const value = raw.startsWith(" ") ? raw.slice(1) : raw
		if (field === "event") eventName = value
		else if (field === "data") dataLines.push(value)
		else if (field === "id" && !value.includes("\0")) lastId = value
	}

	const drain = (final: boolean) => {
		let start = 0
		LINE_END.lastIndex = 0
		for (let match = LINE_END.exec(buffer); match; match = LINE_END.exec(buffer)) {
			const end = match.index + match[0].length
			if (match[0] === "\r" && end === buffer.length && !final) break
			handleLine(buffer.slice(start, match.index))
			start = end
		}
		buffer = buffer.slice(start)
	}

	return {
		push(chunk) {
			buffer += chunk
			drain(false)
		},
		finish() {
			drain(true)
			return buffer.length > 0 || dataLines.length > 0 || eventName !== ""
		},
	}
}
