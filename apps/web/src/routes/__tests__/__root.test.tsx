import { act, screen } from "@testing-library/react"
import { clearToasts, pushToast } from "@web/components/ui"
import { setupApiServer } from "@web/test-utils/api-server"
import { renderAt } from "@web/test-utils/render-app"
import { afterEach, beforeEach, describe, expect, it } from "vitest"
import { Route } from "../__root"
import { ErrorPage, NotFoundPage } from "../_components"

setupApiServer()

const PAGE_LOAD_MS = 5000

beforeEach(clearToasts)
afterEach(clearToasts)

describe("rute akar", () => {
	it.each([
		"/tidak-ada",
		"/app/tidak-ada",
		"/masuk/lainnya",
		"/app/peta/lainnya",
		"/peta/lainnya",
		"/%20",
	])("%s menampilkan halaman tidak ditemukan", async (url) => {
		renderAt(url)

		expect(
			await screen.findByRole("heading", { level: 1, name: "Halaman ini tidak ditemukan" }),
		).toBeInTheDocument()
		expect(screen.getByRole("link", { name: "Kembali ke beranda" })).toHaveAttribute("href", "/")
	})

	it("memakai halaman tidak ditemukan dan halaman galat sendiri", () => {
		expect(Route.options.notFoundComponent).toBe(NotFoundPage)
		expect(Route.options.errorComponent).toBe(ErrorPage)
	})
})

describe("wadah toast di akar", () => {
	it.each(["/", "/masuk", "/tidak-ada"])(
		"menampilkan toast di %s tanpa dipasang per halaman",
		async (url) => {
			renderAt(url)
			await screen.findByRole("heading", { level: 1 }, { timeout: PAGE_LOAD_MS })

			act(() => {
				pushToast({ kind: "success", title: "Tersimpan", text: "Incaran baru" })
			})

			expect(screen.getAllByRole("status")).toHaveLength(1)
			expect(screen.getByRole("status")).toHaveTextContent("Tersimpan")
			expect(screen.getByRole("status")).toHaveTextContent("Incaran baru")
		},
	)

	it("tidak menampilkan apa pun selama belum ada toast", async () => {
		renderAt("/masuk")
		await screen.findByRole(
			"heading",
			{ level: 1, name: "Masuk ke PANDU" },
			{ timeout: PAGE_LOAD_MS },
		)

		expect(screen.queryByRole("status")).not.toBeInTheDocument()
		expect(screen.queryAllByRole("alert").filter((alert) => alert.textContent)).toHaveLength(0)
	})

	it("mempertahankan toast saat pindah halaman", async () => {
		const router = renderAt("/masuk")
		await screen.findByRole(
			"heading",
			{ level: 1, name: "Masuk ke PANDU" },
			{ timeout: PAGE_LOAD_MS },
		)
		act(() => {
			pushToast({ kind: "danger", title: "Gagal menyimpan" })
		})

		await act(() => router.navigate({ to: "/daftar" }))

		expect(
			await screen.findByRole(
				"heading",
				{ level: 1, name: "Buat akun PANDU" },
				{ timeout: PAGE_LOAD_MS },
			),
		).toBeInTheDocument()
		const filled = screen.getAllByRole("alert").filter((alert) => alert.textContent)
		expect(filled).toHaveLength(1)
		expect(filled[0]).toHaveTextContent("Gagal menyimpan")
	})
})
