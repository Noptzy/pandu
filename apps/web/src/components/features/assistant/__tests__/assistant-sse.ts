import { sseResponse } from "@web/libs/event-stream/__tests__/fake-sse.ts"
import { apiServer } from "@web/test-utils/api-server.ts"
import { http } from "msw"

export const APPROVAL_DATA = {
	approvalId: "appr-1",
	kind: "save_watchlist",
	title: "Simpan Coblong ke daftar incaran?",
	description: "Coblong punya skor tertinggi dari tiga kecamatan.",
	details: [{ label: "Kecamatan", value: "Coblong" }],
}

export function frame(event: string, data: unknown): string {
	return `event: ${event}\ndata: ${JSON.stringify(data)}\n\n`
}

export const PLAN = frame("plan", {
	steps: [
		{ id: "s1", title: "Menghitung skor" },
		{ id: "s2", title: "Minta persetujuanmu" },
	],
})

export function step(id: string, status: string, detail = "", map: unknown = null): string {
	return frame("step", { id, status, detail, map })
}

export function answer(text: string, mode: "model" | "local" = "model"): string {
	return frame("answer", { text, mode })
}

export function mockAssistant(...replies: readonly (readonly string[])[]) {
	const bodies: unknown[] = []
	apiServer.use(
		http.post("/api/assistant/messages", async ({ request }) => {
			bodies.push(await request.json())
			const reply = replies[bodies.length - 1] ?? replies.at(-1) ?? []
			return sseResponse(reply)
		}),
	)
	return bodies
}
