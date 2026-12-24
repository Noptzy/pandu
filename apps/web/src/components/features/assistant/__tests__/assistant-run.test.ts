import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { delay, HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { ASSISTANT_COPY } from "../assistant-copy.ts"
import { askAssistant, claimAssistant, onAssistantMap, resetAssistant } from "../assistant-run.ts"
import { assistantActions, assistantStore } from "../assistant-store.ts"
import { APPROVAL_DATA, answer, frame, mockAssistant, PLAN, step } from "./assistant-sse.ts"

setupApiServer()

beforeEach(() => {
	resetAssistant()
	assistantActions.forgetOwner()
})

const CONVERSATION = frame("conversation", { conversationId: "c-1" })
const turns = () => assistantStore.get().turns

function ask(message: string, owner: string | null = null, onApproval?: () => void) {
	return askAssistant({ message, profile: "kopi", owner, onApproval })
}

describe("askAssistant", () => {
	it("mengisi giliran dari aliran dan memberi tahu peta serta persetujuan", async () => {
		const map = vi.fn()
		const approved = vi.fn()
		const stop = onAssistantMap(map)
		mockAssistant([
			PLAN,
			step("s1", "done", "Selesai", { mode: "kopi", select: 3, compare: [] }),
			frame("approval", APPROVAL_DATA),
			answer("Coblong paling tinggi"),
		])
		await ask("Bandingkan", "budi", approved)
		stop()
		expect(turns()[0]).toMatchObject({ running: false, failure: null })
		expect(turns()[0]?.answer?.text).toBe("Coblong paling tinggi")
		expect(map).toHaveBeenCalledWith({ mode: "kopi", select: 3, compare: [] })
		expect(approved).toHaveBeenCalledTimes(1)
	})

	it("meneruskan percakapan hanya untuk pemilik yang sama", async () => {
		const bodies = mockAssistant([CONVERSATION, answer("ya")])
		await ask("satu", "budi")
		await ask("dua", "budi")
		await ask("tiga", "sari")
		expect(bodies).toEqual([
			{ message: "satu", profile: "kopi", conversationId: null },
			{ message: "dua", profile: "kopi", conversationId: "c-1" },
			{ message: "tiga", profile: "kopi", conversationId: null },
		])
	})

	it("melupakan percakapan yang ditolak server agar percobaan berikut bersih", async () => {
		assistantActions.remember("hilang", "budi")
		apiServer.use(
			http.post("/api/assistant/messages", () => new HttpResponse(null, { status: 404 })),
		)
		await ask("halo", "budi")
		expect(turns()[0]?.failure).toBeTruthy()
		expect(assistantStore.get().conversation).toBeNull()
	})

	it("menghentikan giliran lama saat pertanyaan baru dikirim", async () => {
		apiServer.use(
			http.post("/api/assistant/messages", async ({ request }) => {
				const body = (await request.json()) as { message: string }
				if (body.message === "satu") await delay("infinite")
				return new HttpResponse(answer("kedua"), {
					headers: { "content-type": "text/event-stream" },
				})
			}),
		)
		const first = ask("satu")
		const second = ask("dua")
		await Promise.all([first, second])
		expect(turns()[0]?.failure).toBe(ASSISTANT_COPY.stopped)
		expect(turns()[1]?.answer?.text).toBe("kedua")
		expect(turns().every((turn) => !turn.running)).toBe(true)
	})

	it("menandai isi aliran yang rusak tanpa menampilkan isinya", async () => {
		mockAssistant([frame("plan", { steps: "bukan daftar" })])
		await ask("halo")
		expect(turns()[0]?.running).toBe(false)
		expect(turns()[0]?.failure).not.toContain("bukan daftar")
	})

	it("mengosongkan percakapan saat akun berganti, tidak saat pengunjung masuk", async () => {
		mockAssistant([answer("ya")])
		claimAssistant(null)
		await ask("sebagai tamu")
		claimAssistant("budi")
		expect(turns()).toHaveLength(1)
		claimAssistant(null)
		expect(turns()).toHaveLength(0)
	})
})
