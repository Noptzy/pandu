import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { StateBox } from "../state-box.tsx"

describe("StateBox", () => {
	it("menampilkan kegagalan dengan coba lagi dan kode bantuan", async () => {
		const onRetry = vi.fn()
		render(
			<StateBox role="alert" title="Gagal" text="Coba lagi ya" helpCode="AB12" onRetry={onRetry} />,
		)
		expect(screen.getByRole("alert")).toHaveTextContent("Kode bantuan AB12")
		await userEvent.click(screen.getByRole("button", { name: "Coba lagi" }))
		expect(onRetry).toHaveBeenCalledOnce()
	})

	it("menahan tekan berulang selama mencoba lagi", async () => {
		const onRetry = vi.fn()
		render(<StateBox title="Gagal" onRetry={onRetry} isRetrying />)
		await userEvent.click(screen.getByRole("button"))
		expect(onRetry).not.toHaveBeenCalled()
	})

	it("hanya judul bila tidak ada tindakan", () => {
		render(<StateBox title="Belum ada menu" helpCode={null} />)
		expect(screen.queryByRole("button")).toBeNull()
		expect(screen.queryByText(/Kode bantuan/)).toBeNull()
	})
})
