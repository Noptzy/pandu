import { describe, expect, it } from "vitest"
import * as eventStream from "../index.ts"

describe("event-stream barrel", () => {
	it("exposes the hook, runner, parser and error helpers", () => {
		expect(typeof eventStream.useEventStream).toBe("function")
		expect(typeof eventStream.runEventStream).toBe("function")
		expect(typeof eventStream.createSseParser).toBe("function")
		expect(typeof eventStream.EventStreamError).toBe("function")
		expect(eventStream.EVENT_STREAM_MESSAGES.network.length).toBeGreaterThan(0)
	})
})
