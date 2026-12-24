import { screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { FRESH_SESSION } from "@web/test-utils/auth-fixtures.ts"
import { mockServerError, recordBodies } from "@web/test-utils/auth-server.ts"
import { renderAt } from "@web/test-utils/render-app.tsx"
import { afterEach, describe, expect, it, vi } from "vitest"
import {
	createdResponse,
	expectWelcome,
	goToBusinessStep,
	MAP_MOCK,
	REGISTER_VALUES,
	submitBusiness,
} from "./auth-page-helpers.ts"

vi.mock("maplibre-gl", async () => await import(MAP_MOCK))

setupApiServer()

afterEach(() => {
	document.documentElement.classList.remove("dark")
})

describe("rute /daftar", { timeout: 20_000 }, () => {
	it("memakai tata letak terbagi dengan peta skor dan tiga kecamatan teratas di sisi kanan", async () => {
		renderAt("/daftar")
		await screen.findByRole("heading", { level: 1, name: "Buat akun PANDU" })
		const art = screen.getByRole("complementary", { name: "Peta skor kedai kopi Kota Bandung" })
		expect(art).toHaveTextContent("Satu akun untuk satu usaha")
		await waitFor(() => expect(within(art).getAllByRole("listitem")).toHaveLength(3))
		expect(within(art).getAllByRole("listitem")[0]).toHaveTextContent("Kiaracondong70")
	})

	it("menyebut gratis dan langkahnya tanpa menawarkan masuk lewat Google", async () => {
		renderAt("/daftar")
		await screen.findByRole("heading", { level: 1, name: "Buat akun PANDU" })
		expect(screen.getByText("Gratis untuk UMKM. Langkah 1 dari 2, data akunmu.")).toBeVisible()
		expect(screen.queryByRole("button", { name: /Google/ })).toBeNull()
	})

	it("mendaftar dari awal sampai sambutan dengan satu permintaan berisi empat isian", async () => {
		const seen = recordBodies("post", "/api/auth/register", () => createdResponse(FRESH_SESSION))
		const user = userEvent.setup()
		const router = renderAt("/daftar")
		await goToBusinessStep(user)
		expect(screen.getByRole("heading", { level: 1, name: "Apa nama usahamu?" })).toBeVisible()
		await submitBusiness(user)
		await expectWelcome(router)
		expect(seen.bodies).toEqual([REGISTER_VALUES])
		expect(seen.headers[0]?.get("content-type")).toContain("application/json")
	})

	it("kembali ke langkah akun tanpa kehilangan isian", async () => {
		const user = userEvent.setup()
		renderAt("/daftar")
		await goToBusinessStep(user)
		await user.click(screen.getByRole("button", { name: "Kembali" }))
		expect(await screen.findByRole("heading", { level: 1, name: "Buat akun PANDU" })).toBeVisible()
		expect(screen.getByRole("textbox", { name: "Nama kamu" })).toHaveValue("Rani Lestari")
		expect(screen.getByRole("textbox", { name: "Email" })).toHaveValue("rani@kopisenja.id")
	})

	it("tetap di halaman dan tidak menampilkan teks server saat server gagal", async () => {
		mockServerError("post", "/api/auth/register")
		const user = userEvent.setup()
		const router = renderAt("/daftar")
		await goToBusinessStep(user)
		await submitBusiness(user)
		expect(
			await screen.findByText("Layanan sedang bermasalah, coba lagi sebentar."),
		).toBeInTheDocument()
		expect(router.state.location.pathname).toBe("/daftar")
		expect(document.body).not.toHaveTextContent(/INTERNAL_ERROR|Rincian dari server/)
	})

	it("mengikuti mode gelap lewat token tanpa mengubah susunan halaman", async () => {
		document.documentElement.classList.add("dark")
		renderAt("/daftar")
		await screen.findByRole("heading", { level: 1, name: "Buat akun PANDU" })
		expect(document.documentElement).toHaveClass("dark")
		expect(screen.getByRole("link", { name: "PANDU, ke halaman depan" })).toBeInTheDocument()
	})
})
