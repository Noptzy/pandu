import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { LoadFailed } from "../load-failed.tsx"

describe("LoadFailed", () => {
	it("menampilkan sebab, kode bantuan, dan coba lagi", async () => {
		const onRetry = vi.fn()
		render(
			<LoadFailed
				title="Menu belum bisa dimuat"
				failure={{ text: "Koneksi terputus", helpCode: "AB12" }}
				onRetry={onRetry}
				isRetrying={false}
			/>,
		)
		expect(screen.getByRole("alert")).toHaveTextContent("Koneksi terputus")
		expect(screen.getByText("Kode bantuan AB12")).toBeVisible()
		await userEvent.click(screen.getByRole("button", { name: "Coba lagi" }))
		expect(onRetry).toHaveBeenCalledOnce()
	})
})
