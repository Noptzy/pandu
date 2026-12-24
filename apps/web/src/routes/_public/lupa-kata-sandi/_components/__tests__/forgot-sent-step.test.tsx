import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import {
	forgotStore,
	markSent,
	resetForgot,
} from "@web/routes/_public/lupa-kata-sandi/_stores/forgot-store.ts"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { afterEach, describe, expect, it } from "vitest"
import { ForgotSentStep } from "../forgot-sent-step.tsx"

afterEach(resetForgot)

describe("ForgotSentStep", () => {
	it("tidak membocorkan apakah email itu terdaftar", async () => {
		markSent("rani@kopisenja.id")
		renderInRouter(<ForgotSentStep />)
		expect(await screen.findByRole("status")).toHaveTextContent(
			"Kalau rani@kopisenja.id terdaftar di PANDU",
		)
		expect(screen.getByText(/30 menit dan hanya bisa dipakai sekali/)).toBeVisible()
		expect(screen.getByRole("link", { name: "Kembali ke halaman masuk" })).toHaveAttribute(
			"href",
			"/masuk",
		)
	})

	it("kembali ke isian lewat tombol kirim ulang", async () => {
		markSent("rani@kopisenja.id")
		renderInRouter(<ForgotSentStep />)
		await userEvent
			.setup()
			.click(await screen.findByRole("button", { name: "Kirim ulang atau ganti email" }))
		expect(forgotStore.get()).toEqual({ email: "rani@kopisenja.id", sent: false })
	})

	it("memutus email yang sangat panjang agar tidak melebar", async () => {
		markSent(`${"a".repeat(200)}@kopi.id`)
		renderInRouter(<ForgotSentStep />)
		expect(await screen.findByRole("status")).toHaveClass("[overflow-wrap:anywhere]")
	})
})
