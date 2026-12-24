import { describe, expect, it } from "vitest"
import { createSseParser, type SseFrame } from "../sse-parser.ts"

function collect(chunks: readonly string[]) {
	const frames: SseFrame[] = []
	const parser = createSseParser((frame) => frames.push(frame))
	for (const chunk of chunks) parser.push(chunk)
	const incomplete = parser.finish()
	return { frames, incomplete }
}

describe("createSseParser", () => {
	it("reads a named event with data", () => {
		const { frames, incomplete } = collect(['event: token\ndata: {"text":"halo"}\n\n'])
		expect(frames).toEqual([{ event: "token", data: '{"text":"halo"}', id: null }])
		expect(incomplete).toBe(false)
	})

	it("names a frame without an event line message", () => {
		expect(collect(["data: 1\n\n"]).frames[0]?.event).toBe("message")
	})

	it("joins multi-line data with newlines", () => {
		const { frames } = collect(["data: {\n", 'data:   "a": 1\n', "data: }\n\n"])
		expect(frames[0]?.data).toBe('{\n  "a": 1\n}')
	})

	it("keeps colons inside values and strips only one leading space", () => {
		const { frames } = collect(['data: {"a":"b:c"}\n\n', "data:  two\n\n", "data:none\n\n"])
		expect(frames.map((frame) => frame.data)).toEqual(['{"a":"b:c"}', " two", "none"])
	})

	it("ignores comment and keep-alive lines", () => {
		const { frames } = collect([": ping\n\n", ":\n", "data: ok\n", ": between\n", "\n"])
		expect(frames).toHaveLength(1)
		expect(frames[0]?.data).toBe("ok")
	})

	it("accepts LF, CRLF and CR line endings", () => {
		for (const eol of ["\n", "\r\n", "\r"]) {
			const { frames, incomplete } = collect([`event: a${eol}data: 1${eol}${eol}`])
			expect(frames).toEqual([{ event: "a", data: "1", id: null }])
			expect(incomplete).toBe(false)
		}
	})

	it("yields the same frames wherever the chunks are split", () => {
		const wire = 'event: a\r\ndata: {"n":1}\r\n\r\n: keep\n\nevent: b\ndata: x\ndata: y\n\n'
		const whole = collect([wire]).frames
		for (let cut = 1; cut < wire.length; cut += 1) {
			expect(collect([wire.slice(0, cut), wire.slice(cut)]).frames).toEqual(whole)
		}
		expect(collect([...wire]).frames).toEqual(whole)
		expect(whole).toHaveLength(2)
	})

	it("waits for the next chunk when a chunk ends on a carriage return", () => {
		const frames: SseFrame[] = []
		const parser = createSseParser((frame) => frames.push(frame))
		parser.push("data: a\r")
		parser.push("\n\r")
		expect(frames).toHaveLength(0)
		parser.push("\n")
		expect(frames).toHaveLength(1)
		expect(parser.finish()).toBe(false)
	})

	it("flushes a held carriage return when the stream ends", () => {
		const { frames, incomplete } = collect(["data: a\r\r"])
		expect(frames).toHaveLength(1)
		expect(incomplete).toBe(false)
	})

	it("treats a line without a colon as a field with an empty value", () => {
		const { frames } = collect(["data\n\n", "data: x\ndata\n\n"])
		expect(frames.map((frame) => frame.data)).toEqual(["", "x\n"])
	})

	it("does not dispatch a frame that has no data and forgets its event name", () => {
		const { frames } = collect(["event: ping\n\n", "data: 1\n\n"])
		expect(frames).toEqual([{ event: "message", data: "1", id: null }])
	})

	it("remembers the last id across frames and drops ids with a null character", () => {
		const { frames } = collect(["id: 7\ndata: a\n\n", "data: b\n\n", "id: x\0y\ndata: c\n\n"])
		expect(frames.map((frame) => frame.id)).toEqual(["7", "7", "7"])
	})

	it("ignores retry and unknown fields", () => {
		const { frames } = collect(["retry: 3000\nfoo: bar\ndata: a\n\n"])
		expect(frames).toEqual([{ event: "message", data: "a", id: null }])
	})

	it("produces nothing for empty input and blank lines", () => {
		expect(collect([]).frames).toEqual([])
		expect(collect(["", "\n\n\n"])).toEqual({ frames: [], incomplete: false })
	})

	it("reports a frame that was cut before its blank line", () => {
		expect(collect(["data: a\n"]).incomplete).toBe(true)
		expect(collect(["event: a\ndata: 1\n"]).incomplete).toBe(true)
		expect(collect(["event: a\n"]).incomplete).toBe(true)
	})

	it("reports a line that was cut in the middle", () => {
		expect(collect(['data: {"a"']).incomplete).toBe(true)
		expect(collect(["data: ok\n\ndata: {"]).incomplete).toBe(true)
	})

	it("delivers complete frames before a cut one", () => {
		const { frames, incomplete } = collect(["data: 1\n\ndata: 2\n\ndata: 3"])
		expect(frames.map((frame) => frame.data)).toEqual(["1", "2"])
		expect(incomplete).toBe(true)
	})
})
