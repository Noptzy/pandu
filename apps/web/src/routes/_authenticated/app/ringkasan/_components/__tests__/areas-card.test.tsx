import { screen } from "@testing-library/react"
import {
	mockHome,
	watched,
} from "@web/routes/_authenticated/app/ringkasan/__tests__/home-fixtures.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures.ts"
import { mockServerError } from "@web/test-utils/auth-server.ts"
import { renderPart } from "@web/test-utils/render-part.tsx"
import { createRef } from "react"
import { describe, expect, it } from "vitest"
import { AreasCard } from "../areas-card.tsx"

setupApiServer()

const card = () => <AreasCard headingRef={createRef()} />

describe("AreasCard", { timeout: 20_000 }, () => {
	it("menautkan tiap area ke petanya", async () => {
		const areaName = "Bojongloa".repeat(9)
		await renderPart(card(), areaName, {
			setup: () => mockHome({ watchlist: [{ ...watched(4), areaName }] }),
		})
		expect(screen.getByRole("link", { name: new RegExp(areaName) })).toHaveAttribute(
			"href",
			"/app/peta?area=4&mode=kopi",
		)
		expect(screen.getByRole("link", { name: "Lihat semua" })).toHaveAttribute(
			"href",
			"/app/peta?tab=incaran",
		)
	})

	it("mengajak membuka peta saat belum ada area", async () => {
		await renderPart(card(), "Buka peta", {
			setup: () => mockHome({ business: { ...SAVED_BUSINESS, areaId: null as unknown as number } }),
		})
		expect(screen.queryByRole("link", { name: "Lihat semua" })).toBeNull()
	})

	it("menawarkan coba lagi saat gagal", async () => {
		await renderPart(card(), "Area incaran belum bisa dimuat", {
			setup: () => {
				mockHome()
				mockServerError("get", "/api/watchlist")
			},
		})
		expect(screen.getByRole("alert")).toHaveTextContent("Coba lagi")
	})
})
