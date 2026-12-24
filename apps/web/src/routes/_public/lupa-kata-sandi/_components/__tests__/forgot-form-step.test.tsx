import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { clearToasts } from "@web/components/ui"
import { resetForgot } from "@web/routes/_public/lupa-kata-sandi/_stores/forgot-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { mockFieldErrors, mockNetworkFailure, mockRateLimit } from "@web/test-utils/auth-server"
import { createTestQueryClient } from "@web/test-utils/query-wrapper"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { afterEach, describe, expect, it } from "vitest"
import { ForgotFormStep } from "../forgot-form-step.tsx"

setupApiServer()
afterEach(() => {
	resetForgot()
	clearToasts()
})

const PATH = "/api/auth/forgot-password"

async function open() {
	renderInRouter(<ForgotFormStep />, createTestQueryClient())
	const box = await screen.findByRole("textbox", { name: "Email" })
	return { box, user: userEvent.setup() }
}

describe("ForgotFormStep", () => {
	it("menjelaskan apa yang terjadi dan memberi jalan kembali", async () => {
		await open()
		expect(screen.getByRole("heading", { level: 1, name: "Lupa kata sandi" })).toBeVisible()
		expect(screen.getByText(/Kami kirim tautan/)).toBeVisible()
		expect(screen.getByRole("link", { name: "Kembali ke halaman masuk" })).toHaveAttribute(
			"href",
			"/masuk",
		)
	})

	it("menunjuk kesalahan email di bawah isiannya", async () => {
		const { box, user } = await open()
		await user.type(box, "rani{Enter}")
		expect(await screen.findByText("Tulis email dengan format nama@domain.id")).toBeVisible()
		expect(box).toHaveFocus()
	})

	it("memetakan galat 422 server ke isian email", async () => {
		mockFieldErrors("post", PATH, 422, "VALIDATION_FAILED", [
			{ location: "body.email", code: "EMAIL_INVALID" },
		])
		const { box, user } = await open()
		await user.type(box, "rani@kopisenja.id{Enter}")
		expect(await screen.findByText("Tulis email dengan format nama@domain.id")).toBeVisible()
		expect(screen.queryByText("Rincian dari server.")).toBeNull()
	})

	it("memberi pesan umum saat jaringan putus dan menyimpan yang sudah diketik", async () => {
		mockNetworkFailure("post", PATH)
		const { box, user } = await open()
		await user.type(box, "rani@kopisenja.id{Enter}")
		expect(await screen.findByRole("alert")).toHaveTextContent(
			"Layanan sedang bermasalah, coba lagi sebentar.",
		)
		expect(box).toHaveValue("rani@kopisenja.id")
	})

	it("menghitung mundur setelah terlalu sering meminta", async () => {
		mockRateLimit(PATH, 30)
		const { box, user } = await open()
		await user.type(box, "rani@kopisenja.id{Enter}")
		const button = await screen.findByRole("button", { name: /Coba lagi dalam \d+ detik/ })
		expect(button).toBeDisabled()
		expect(screen.getByRole("alert")).toHaveTextContent("Terlalu sering mencoba.")
	})
})
