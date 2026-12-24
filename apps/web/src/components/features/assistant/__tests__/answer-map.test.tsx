import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import type { ReactNode } from "react"
import { describe, expect, it, vi } from "vitest"
import { AnswerMap } from "../answer-map.tsx"

vi.mock("maplibre-gl", async () => await import("../../map/__tests__/fake-maplibre.ts"))

setupApiServer()

type Wrapper = (props: { children: ReactNode }) => ReactNode

function show(wrapper: Wrapper, pickedArea: number | null = null) {
	const onOpen = vi.fn()
	render(
		<AnswerMap mode="kopi" areaIds={[]} pickedArea={pickedArea} onPick={vi.fn()} onOpen={onOpen} />,
		{ wrapper },
	)
	return onOpen
}

describe("AnswerMap", { timeout: 20_000 }, () => {
	it("menampilkan peta di dalam jawaban dan bisa dibuka di halaman Peta", async () => {
		const onOpen = show(createPetaWrapper().wrapper)
		expect(await screen.findByRole("figure")).toHaveTextContent("Makin tua warnanya")
		await userEvent.click(screen.getByRole("button", { name: "Buka di Peta" }))
		expect(onOpen).toHaveBeenCalledOnce()
	})

	it("mengganti keterangan dengan kecamatan yang dipilih", async () => {
		show(createPetaWrapper().wrapper, 1)
		expect(await screen.findByText(/, skor \d+, peringkat/)).toBeInTheDocument()
	})

	it("menjaga isi jawaban saat data peta gagal dimuat", async () => {
		vi.spyOn(console, "error").mockImplementation(() => undefined)
		apiServer.use(http.get("/api/map/areas", () => HttpResponse.json({}, { status: 403 })))
		show(queryWrapper(createTestQueryClient()))
		expect(await screen.findByRole("alert")).toHaveTextContent("Peta belum bisa ditampilkan")
		expect(screen.getByRole("button", { name: "Buka di Peta" })).toBeEnabled()
	})
})
