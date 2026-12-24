import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { renderInRouter } from "@web/test-utils/render-app"
import { describe, expect, it, vi } from "vitest"
import { ErrorPage } from "../error-page"

const rawMessage = "TypeError: Cannot read properties of undefined at /srv/api/handler.rs:42"

function renderError(error: Error, reset = vi.fn()) {
	return renderInRouter(<ErrorPage error={error} reset={reset} />)
}

describe("ErrorPage", () => {
	it("menjelaskan masalahnya tanpa teks galat mentah", async () => {
		renderError(new Error(rawMessage))

		expect(
			await screen.findByRole("heading", { level: 1, name: "Ada yang salah di sistem kami" }),
		).toBeInTheDocument()
		expect(screen.queryByText(/TypeError|handler\.rs|undefined/)).not.toBeInTheDocument()
		expect(document.body).not.toHaveTextContent(/TypeError|handler\.rs|undefined/)
	})

	it.each([
		["markup", new Error("<img src=x onerror=alert(1)> <b>galat</b>")],
		["pesan sangat panjang", new Error(`galat-server-${"x".repeat(5000)}`)],
		[
			"bidang tambahan dari server",
			Object.assign(new Error("boom"), { status: 500, body: "SQL syntax error" }),
		],
		[
			"penyebab bersarang",
			new Error("luar", { cause: new Error("dalam: kata sandi basis data salah") }),
		],
	])("tidak menampilkan galat mentah untuk %s", async (_label, error) => {
		renderError(error)

		await screen.findByRole("heading", { level: 1, name: "Ada yang salah di sistem kami" })
		expect(document.body).not.toHaveTextContent(
			/galat-server|onerror|SQL syntax|basis data|boom|dalam/,
		)
		expect(document.querySelector("img, b")).not.toBeInTheDocument()
	})

	it("memakai tombol dari ui, bukan tombol bawaan peramban", async () => {
		renderError(new Error(rawMessage))

		const button = await screen.findByRole("button", { name: "Coba lagi" })

		expect(button).toHaveAttribute("type", "button")
		expect(button).toHaveClass("cursor-pointer", "border-border-strong", "bg-surface", "text-text")
		expect(button.className).not.toMatch(/#[0-9a-f]{3,8}|rgba?\(/i)
	})

	it("tetap rapi ketika galat tidak punya pesan", async () => {
		renderError(new Error(""))

		expect(await screen.findByRole("button", { name: "Coba lagi" })).toBeInTheDocument()
		expect(screen.getByRole("link", { name: "Kembali ke beranda" })).toHaveAttribute("href", "/")
	})

	it.each(["{Enter}", " "])("menjalankan reset sekali dari papan ketik dengan %j", async (key) => {
		const reset = vi.fn()
		renderError(new Error(rawMessage), reset)
		const button = await screen.findByRole("button", { name: "Coba lagi" })

		button.focus()
		await userEvent.keyboard(key)

		expect(reset).toHaveBeenCalledTimes(1)
	})

	it("menjalankan reset saat Coba lagi ditekan", async () => {
		const reset = vi.fn()
		renderError(new Error(rawMessage), reset)

		await userEvent.click(await screen.findByRole("button", { name: "Coba lagi" }))

		expect(reset).toHaveBeenCalledTimes(1)
	})
})
