import { describe, expect, it } from "vitest"
import { ASSISTANT_COPY } from "../assistant-copy.ts"
import { type AssistantEvent, parseAssistantEvent } from "../assistant-events.ts"
import { applyEvent, newTurn, settleTurn, type Turn } from "../assistant-turns.ts"
import { APPROVAL_DATA } from "./assistant-sse.ts"

function run(...events: [string, unknown][]): Turn {
	return events.reduce(
		(turn, [name, data]) => applyEvent(turn, parseAssistantEvent(name, data) as AssistantEvent),
		newTurn(1, "halo"),
	)
}

const PLAN: [string, unknown] = [
	"plan",
	{
		steps: [
			{ id: "s1", title: "Cari" },
			{ id: "s2", title: "Hitung" },
		],
	},
]

describe("applyEvent", () => {
	it("menyusun rencana lalu mengubah keadaan tiap langkah", () => {
		const turn = run(
			PLAN,
			["step", { id: "s1", status: "done", detail: "3 kecamatan" }],
			["step", { id: "s2", status: "running", detail: "" }],
		)
		expect(turn.steps.map((step) => step.state)).toEqual(["done", "doing"])
		expect(turn.steps[0]?.detail).toBe("3 kecamatan")
	})

	it("mempertahankan keadaan lama saat rencana dikirim ulang dengan langkah tambahan", () => {
		const turn = run(
			PLAN,
			["step", { id: "s1", status: "done", detail: "ok" }],
			[
				"plan",
				{
					steps: [
						{ id: "s1", title: "Cari" },
						{ id: "s2", title: "Hitung" },
						{ id: "s3", title: "Simpan" },
					],
				},
			],
		)
		expect(turn.steps.map((step) => step.state)).toEqual(["done", "todo", "todo"])
		expect(turn.steps[0]?.detail).toBe("ok")
	})

	it("mengabaikan langkah yang tidak ada di rencana", () => {
		const turn = run(PLAN, ["step", { id: "s9", status: "done", detail: "" }])
		expect(turn.steps.map((step) => step.state)).toEqual(["todo", "todo"])
	})

	it("tidak menggandakan kartu persetujuan yang sama", () => {
		const turn = run(["approval", APPROVAL_DATA], ["approval", APPROVAL_DATA])
		expect(turn.approvals).toHaveLength(1)
	})

	it("memakai kalimat sendiri untuk galat dari server", () => {
		const turn = run(["error", { message: "SQLSTATE 500" }])
		expect(turn.failure).toBe(ASSISTANT_COPY.unreachable)
	})
})

describe("settleTurn", () => {
	it("menandai jawaban yang selesai tanpa galat", () => {
		const turn = settleTurn(run(["answer", { text: "Beres", mode: "model" }]), {
			status: "done",
			message: null,
		} as never)
		expect(turn).toMatchObject({ running: false, failure: null })
	})

	it("menganggap aliran yang habis tanpa jawaban sebagai terputus", () => {
		const running = run(PLAN, ["step", { id: "s1", status: "running", detail: "" }])
		const turn = settleTurn(running, { status: "done" } as never)
		expect(turn.failure).toBe(ASSISTANT_COPY.unreachable)
		expect(turn.steps[0]?.state).toBe("failed")
	})

	it("memakai pesan aman dari aliran saat gagal", () => {
		const turn = settleTurn(run(), { status: "error", message: "Sambungan terputus" } as never)
		expect(turn.failure).toBe("Sambungan terputus")
	})

	it("tetap menganggap berhasil bila jawaban sudah diterima sebelum sambungan putus", () => {
		const answered = run(["answer", { text: "Beres", mode: "model" }])
		const turn = settleTurn(answered, { status: "error", message: "putus" } as never)
		expect(turn.failure).toBeNull()
	})

	it("menandai giliran yang dihentikan", () => {
		const turn = settleTurn(run(PLAN), { status: "aborted" } as never)
		expect(turn).toMatchObject({ failure: ASSISTANT_COPY.stopped, stopped: true })
	})
})
