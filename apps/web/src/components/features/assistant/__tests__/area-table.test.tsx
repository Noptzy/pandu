import { render, screen } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockCompare } from "@web/test-utils/card-fixtures.ts"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper.tsx"
import { Suspense } from "react"
import { beforeEach, describe, expect, it } from "vitest"
import { AreaTable, AreaTableSkeleton } from "../area-table.tsx"

setupApiServer()
beforeEach(() => mockCompare())

const show = (hasLetters: boolean) =>
	render(
		<Suspense fallback={<AreaTableSkeleton />}>
			<AreaTable ids={[1, 2, 3]} mode="makan" hasLetters={hasLetters} />
		</Suspense>,
		{ wrapper: queryWrapper(createTestQueryClient()) },
	)

describe("AreaTable", () => {
	it("menampilkan kerangka lalu satu baris per kecamatan dengan hurufnya", async () => {
		show(true)
		expect(screen.getByRole("status", { name: "Memuat tabel perbandingan" })).toBeInTheDocument()
		expect(await screen.findByText("A")).toBeVisible()
		expect(screen.getAllByRole("row")).toHaveLength(4)
		expect(screen.getAllByText(/restoran$/)).toHaveLength(3)
	})

	it("tanpa huruf di halaman depan, karena petanya tidak ditampilkan", async () => {
		show(false)
		expect(await screen.findAllByText(/restoran$/)).toHaveLength(3)
		expect(screen.queryByText("A")).toBeNull()
	})
})
