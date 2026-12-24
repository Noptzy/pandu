import { useSuspenseQuery } from "@tanstack/react-query"
import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper.tsx"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { SectionBoundary } from "../section-boundary.tsx"

const load = vi.fn<() => Promise<string>>()

function Part() {
	return <p>{useSuspenseQuery({ queryKey: ["bagian"], queryFn: load }).data}</p>
}

beforeEach(() => {
	load.mockReset()
	vi.spyOn(console, "error").mockImplementation(() => undefined)
})

const show = () =>
	render(
		<>
			<p>jawaban</p>
			<SectionBoundary name="tabel" failedText="Tabel gagal dimuat." pending={<p>memuat</p>}>
				<Part />
			</SectionBoundary>
		</>,
		{ wrapper: queryWrapper(createTestQueryClient()) },
	)

describe("SectionBoundary", () => {
	it("menampilkan pengganti lalu isinya", async () => {
		load.mockResolvedValue("isi tabel")
		show()
		expect(screen.getByText("memuat")).toBeVisible()
		expect(await screen.findByText("isi tabel")).toBeVisible()
	})

	it("menahan galat di satu bagian dan pulih setelah dicoba lagi", async () => {
		load.mockRejectedValueOnce(new Error("rahasia server")).mockResolvedValue("isi tabel")
		show()
		expect(await screen.findByRole("alert")).toHaveTextContent("Tabel gagal dimuat.")
		expect(screen.getByText("jawaban")).toBeVisible()
		expect(screen.queryByText(/rahasia server/)).toBeNull()
		await userEvent.click(screen.getByRole("button", { name: "Coba lagi" }))
		expect(await screen.findByText("isi tabel")).toBeVisible()
	})
})
