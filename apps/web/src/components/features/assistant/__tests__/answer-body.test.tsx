import { screen } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockCompare } from "@web/test-utils/card-fixtures.ts"
import { renderPart } from "@web/test-utils/render-part.tsx"
import { describe, expect, it, vi } from "vitest"
import { AnswerBody } from "../answer-body.tsx"
import type { Turn } from "../assistant-turns.ts"
import type { ChatSettings } from "../chat-context.ts"
import { answered, mapOf, PENDING, rowOf } from "./turn-samples.ts"

setupApiServer()

const show = (turn: Turn, changes: Partial<ChatSettings> = {}) =>
	renderPart(
		<AnswerBody
			turn={turn}
			settings={{ variant: "narrow", isGuest: false, known: [], onOpenMap: vi.fn(), ...changes }}
		/>,
		"Beres",
		{ setup: () => mockCompare() },
	)

describe("AnswerBody", { timeout: 20_000 }, () => {
	it("menampilkan tabel perbandingan dan tautan ke peta", async () => {
		const onOpenMap = vi.fn()
		const { user } = await show(answered({ map: mapOf(null, [1, 2, 3]) }), { onOpenMap })
		expect(await screen.findByRole("table")).toBeVisible()
		await user.click(screen.getByRole("button", { name: "Lihat di peta" }))
		expect(onOpenMap).toHaveBeenCalledOnce()
	})

	it("menampilkan rencana produksi dan permintaan izin dengan dua pilihan", async () => {
		await show(answered({ production: [rowOf({})], approvals: [PENDING] }))
		expect(screen.getByRole("table")).toHaveTextContent("Seblak")
		expect(screen.getByRole("button", { name: "Simpan" })).toBeEnabled()
		expect(screen.getByRole("button", { name: "Jangan simpan" })).toBeEnabled()
	})

	it("mengajak tamu masuk bila jawabannya butuh akun", async () => {
		await show(answered({ signIn: { title: "Daftar dulu", description: "Butuh akun." } }))
		expect(screen.getByRole("region", { name: "Daftar dulu" })).toBeVisible()
	})
})
