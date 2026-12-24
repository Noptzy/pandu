import { render, screen } from "@testing-library/react"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { DashboardMap } from "../dashboard-map.tsx"

const state = vi.hoisted(() => ({ view: { map: {}, note: null as string | null } }))

vi.mock("@web/routes/_authenticated/app/peta/_hooks/use-dashboard-map.ts", () => ({
	useDashboardMap: () => state.view,
}))
vi.mock("@web/components/features/map", () => ({
	AreaMap: () => <section aria-label="Peta uji" />,
}))

beforeEach(() => {
	state.view = { map: {}, note: null }
})

describe("DashboardMap", () => {
	it("menggambar peta tanpa catatan", () => {
		render(<DashboardMap />)
		expect(screen.getByRole("region", { name: "Peta uji" })).toBeInTheDocument()
		expect(screen.queryByRole("status")).toBeNull()
	})

	it("memberi tahu saat peta bermasalah", () => {
		state.view = { map: {}, note: "Peta jalan tidak termuat" }
		render(<DashboardMap />)
		expect(screen.getByRole("status")).toHaveTextContent("Peta jalan tidak termuat")
	})
})
