import { screen, waitFor } from "@testing-library/react"
import {
	makePriority,
	mockPriority,
} from "@web/routes/_authenticated/app/produksi/__tests__/priority-fixtures.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { mockServerError } from "@web/test-utils/auth-server"
import { renderPart } from "@web/test-utils/render-part"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { PriorityTab } from "../priority-tab.tsx"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

const openedTab = () => routeApiState.navigate.mock.lastCall?.[0].search.tab

describe("PriorityTab", { timeout: 20_000 }, () => {
	beforeEach(() => resetRouteApi())

	it("menampilkan tanggal, tabel, dan membuka baris lain saat diklik", async () => {
		const { user } = await renderPart(<PriorityTab />, "Jumat, 25 Desember: 71 porsi", {
			setup: () => mockPriority(),
		})
		expect(screen.queryByText("Margin per porsi")).toBeNull()
		expect(screen.getByText(/menu perlu dibuat/)).toBeInTheDocument()
		await user.click(screen.getByText("31"))
		expect(screen.getAllByText("Margin per porsi")).toHaveLength(1)
		await user.click(screen.getByRole("button", { name: /Rice Bowl Ayam/ }))
		expect(screen.queryByText("Margin per porsi")).toBeNull()
		await user.click(screen.getByRole("button", { name: "Ubah bobot" }))
		expect(openedTab()).toBe("bobot")
	})

	it("mengajak menambah menu saat daftar kosong", async () => {
		const { user } = await renderPart(<PriorityTab />, "Belum ada menu", {
			setup: () => mockPriority(makePriority({ items: [] })),
		})
		expect(screen.queryByRole("table")).toBeNull()
		await user.click(screen.getByRole("button", { name: "Buka daftar menu" }))
		expect(openedTab()).toBe("menu")
	})

	it("mengajak mencatat penjualan saat belum ada", async () => {
		const { user } = await renderPart(<PriorityTab />, "Catat penjualan", {
			setup: () => mockPriority(makePriority({ salesRows: 0 })),
		})
		await user.click(screen.getByRole("button", { name: "Catat penjualan" }))
		expect(openedTab()).toBe("penjualan")
	})

	it("menawarkan coba lagi dengan kode bantuan saat server gagal", async () => {
		const { user } = await renderPart(<PriorityTab />, "Prioritas produksi belum bisa dimuat", {
			setup: () => mockServerError("get", "/api/production/priority"),
		})
		expect(screen.getByRole("alert")).toHaveTextContent("Kode bantuan")
		expect(screen.queryByText("Rincian dari server.")).toBeNull()
		mockPriority()
		await user.click(screen.getByRole("button", { name: "Coba lagi" }))
		await waitFor(() => expect(screen.getByRole("table")).toBeInTheDocument())
	})
})
