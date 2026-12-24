import { describe, expect, it } from "vitest"
import {
	EVENT_STREAM_MESSAGES,
	EventStreamError,
	type EventStreamErrorKind,
	errorKindForStatus,
	toEventStreamError,
} from "../event-stream-errors.ts"

const KINDS = Object.keys(EVENT_STREAM_MESSAGES) as EventStreamErrorKind[]

describe("EVENT_STREAM_MESSAGES", () => {
	it("has a plain Indonesian sentence for every kind", () => {
		expect(KINDS).toHaveLength(7)
		for (const kind of KINDS) {
			const message = EVENT_STREAM_MESSAGES[kind]
			expect(message.length).toBeGreaterThan(20)
			expect(message.endsWith(".")).toBe(true)
			expect(message).not.toContain("!")
		}
	})

	it("never mentions technical terms", () => {
		for (const kind of KINDS) {
			expect(EVENT_STREAM_MESSAGES[kind]).not.toMatch(/json|http|fetch|stream|error|\d{3}/i)
		}
	})
})

describe("EventStreamError", () => {
	it("carries its kind and the matching message", () => {
		const error = new EventStreamError("malformed")
		expect(error).toBeInstanceOf(Error)
		expect(error.kind).toBe("malformed")
		expect(error.message).toBe(EVENT_STREAM_MESSAGES.malformed)
		expect(error.name).toBe("EventStreamError")
	})
})

describe("errorKindForStatus", () => {
	it("maps session, rate limit, server and other failures", () => {
		expect(errorKindForStatus(401)).toBe("auth")
		expect(errorKindForStatus(403)).toBe("auth")
		expect(errorKindForStatus(429)).toBe("busy")
		expect(errorKindForStatus(500)).toBe("server")
		expect(errorKindForStatus(503)).toBe("server")
		expect(errorKindForStatus(400)).toBe("request")
		expect(errorKindForStatus(404)).toBe("request")
		expect(errorKindForStatus(0)).toBe("request")
	})
})

describe("toEventStreamError", () => {
	it("keeps an existing stream error", () => {
		const original = new EventStreamError("network")
		expect(toEventStreamError(original)).toBe(original)
	})

	it("hides the text of any other failure", () => {
		const converted = toEventStreamError(new Error("pq: relation users does not exist"))
		expect(converted.kind).toBe("unknown")
		expect(converted.message).toBe(EVENT_STREAM_MESSAGES.unknown)
		expect(converted.message).not.toContain("pq")
	})

	it("handles values that are not errors", () => {
		expect(toEventStreamError(undefined).kind).toBe("unknown")
		expect(toEventStreamError("boom").kind).toBe("unknown")
		expect(toEventStreamError(null).kind).toBe("unknown")
	})
})
