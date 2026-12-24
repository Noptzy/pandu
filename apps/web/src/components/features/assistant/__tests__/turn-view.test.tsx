import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockCompare } from "@web/test-utils/card-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { describe, expect, it, vi } from "vitest"
import type { Turn } from "../assistant-turns.ts"
import type { ChatSettings } from "../chat-context.ts"
import { TurnView } from "../turn-view.tsx"
import { answered, mapOf, PENDING, rowOf, turnWith } from "./turn-samples.ts"

setupApiServer()

type Options = Partial<ChatSettings> & { canAsk?: boolean }

function setup(turn: Turn, { canAsk = true, ...settings }: Options = {}) {
	const actions = { onRetry: vi.fn(), onAsk: vi.fn() }
	const onOpenMap = vi.fn()
	renderInRouter(
		<TurnView
			turn={turn}
			settings={{ variant: "narrow", isGuest: false, known: [], onOpenMap, ...settings }}
			isLast
			canAsk={canAsk}
			{...actions}
		/>,
		createTestQueryClient(),
	)
	return { ...actions, onOpenMap, user: userEvent.setup() }
}

describe("TurnView", () => {
	it("menunjukkan pertanyaan dan apa yang sedang dikerjakan", async () => {
		setup(turnWith({ question: "Bandingkan" }))
		expect(await screen.findByText("Bandingkan")).toBeVisible()
		expect(screen.getByRole("status")).toHaveTextContent("Membaca pertanyaanmu")
	})

	it("menampilkan jawaban sebagai teks biasa, bukan HTML", async () => {
		setup(answered({ answer: { text: "<img src=x onerror=alert(1)>", mode: "model" } }))
		expect(await screen.findByText("<img src=x onerror=alert(1)>")).toBeVisible()
		expect(document.querySelector("img[src='x']")).toBeNull()
	})

	it("meminta izin dengan kalimat biasa", async () => {
		setup(answered({ approvals: [PENDING] }))
		expect(await screen.findByRole("button", { name: "Simpan" })).toBeVisible()
		expect(screen.getByRole("button", { name: "Jangan simpan" })).toBeVisible()
	})

	it("memakai keputusan yang sudah diambil di tempat lain", async () => {
		setup(answered({ approvals: [PENDING] }), { known: [{ ...PENDING, status: "rejected" }] })
		expect(await screen.findByText("Tidak disimpan")).toBeVisible()
		expect(screen.queryByRole("button", { name: "Simpan" })).toBeNull()
	})

	it("menampilkan rencana produksi tanpa menu yang dilewati", async () => {
		setup(answered({ production: [rowOf({}), rowOf({ name: "Dimsum Ayam", quantity: 0 })] }))
		expect(await screen.findByRole("table")).toHaveTextContent("Seblak")
		expect(screen.getByRole("table")).not.toHaveTextContent("Dimsum Ayam")
	})

	it("membandingkan kecamatan dan menawarkan simpan kepada tamu", async () => {
		mockCompare()
		setup(answered({ map: mapOf(1, [1, 2, 3]) }), { isGuest: true })
		expect(await screen.findAllByRole("row")).toHaveLength(4)
		expect(await screen.findByRole("button", { name: "Simpan" })).toBeVisible()
	})

	it("menawarkan coba lagi dengan pertanyaan yang sama saat gagal", async () => {
		const { user, onRetry } = setup(
			turnWith({ question: "Bandingkan", running: false, failure: "Sambungan terputus" }),
		)
		expect(await screen.findByRole("alert")).toHaveTextContent("Sambungan terputus")
		await user.click(screen.getByRole("button", { name: "Jawab lagi" }))
		expect(onRetry).toHaveBeenCalledWith(1, "Bandingkan")
	})

	it("menahan coba lagi selagi giliran lain berjalan", async () => {
		setup(turnWith({ running: false, failure: "putus" }), { canAsk: false })
		expect(await screen.findByRole("button", { name: "Jawab lagi" })).toBeDisabled()
	})

	it("tidak menawarkan alat dan pertanyaan lanjutan di landing", async () => {
		setup(answered({ production: [rowOf({ name: "Dimsum", stock: 9, quantity: 0 })] }), {
			variant: "plain",
		})
		expect(await screen.findByText("Beres")).toBeVisible()
		expect(screen.queryByRole("button", { name: "Salin jawaban" })).toBeNull()
		expect(screen.queryByRole("button", { name: /^Kenapa/ })).toBeNull()
	})
})
