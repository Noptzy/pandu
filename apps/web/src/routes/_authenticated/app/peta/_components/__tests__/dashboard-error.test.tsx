import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { DashboardError } from "../dashboard-error.tsx"

const view = vi.hoisted(() => ({
	title: "Peta belum bisa dimuat",
	message: "Layanan sedang bermasalah, coba lagi sebentar.",
	supportCode: "Kode bantuan: abc12345",
	retry: vi.fn(),
}))

vi.mock("@web/routes/peta/_hooks/use-peta-error.ts", () => ({ usePetaError: () => view }))

describe("DashboardError", () => {
	it("menjelaskan galat, menampilkan kode bantuan, dan bisa dicoba lagi", async () => {
		render(<DashboardError error={new Error("rahasia server")} reset={() => undefined} />)
		expect(screen.getByRole("alert")).toHaveTextContent(view.message)
		expect(screen.getByText(view.supportCode)).toBeInTheDocument()
		expect(document.body).not.toHaveTextContent("rahasia server")
		await userEvent.click(screen.getByRole("button", { name: "Coba lagi" }))
		expect(view.retry).toHaveBeenCalled()
	})
})
