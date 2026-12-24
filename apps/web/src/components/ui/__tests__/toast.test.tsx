import { act, render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { Dialog } from "../dialog.tsx"
import { Sheet } from "../sheet.tsx"
import { ToastViewport } from "../toast.tsx"
import { clearToasts, pushToast, TOAST_AUTO_CLOSE_MS, TOAST_FADE_MS } from "../toast-store.ts"

const icons = {
	success: <svg data-testid="icon-success" aria-hidden="true" />,
	info: <svg data-testid="icon-info" aria-hidden="true" />,
	danger: <svg data-testid="icon-danger" aria-hidden="true" />,
	close: <svg data-testid="icon-close" aria-hidden="true" />,
}

describe("ToastViewport", () => {
	beforeEach(() => {
		vi.useFakeTimers()
		clearToasts()
	})

	afterEach(() => {
		clearToasts()
		vi.useRealTimers()
	})

	it("renders nothing visible while the queue is empty", () => {
		render(<ToastViewport icons={icons} />)

		expect(screen.queryByRole("status")).not.toBeInTheDocument()
		expect(screen.queryByRole("alert")).not.toBeInTheDocument()
	})

	it("announces success and info as status with their icon", () => {
		render(<ToastViewport icons={icons} />)

		act(() => {
			pushToast({ kind: "success", title: "Tersimpan", text: "Incaran baru" })
			pushToast({ kind: "info", title: "Maksimal 3 kecamatan" })
		})

		const statuses = screen.getAllByRole("status")
		expect(statuses).toHaveLength(2)
		expect(statuses[0]).toHaveTextContent("Tersimpan")
		expect(statuses[0]).toHaveTextContent("Incaran baru")
		expect(screen.getByTestId("icon-success")).toBeInTheDocument()
		expect(screen.getByTestId("icon-info")).toBeInTheDocument()
	})

	it("announces danger as an alert", () => {
		render(<ToastViewport icons={icons} />)

		act(() => {
			pushToast({ kind: "danger", title: "Gagal menyimpan" })
		})

		expect(screen.getByRole("alert")).toHaveTextContent("Gagal menyimpan")
		expect(screen.getByTestId("icon-danger")).toBeInTheDocument()
	})

	it("leaves out the detail line when no text is given", () => {
		render(<ToastViewport icons={icons} />)

		act(() => {
			pushToast({ kind: "info", title: "Hanya judul" })
		})

		expect(screen.getByRole("status").querySelectorAll("p")).toHaveLength(1)
	})

	it("shows at most three toasts", () => {
		render(<ToastViewport icons={icons} />)

		act(() => {
			for (const title of ["a", "b", "c", "d"]) pushToast({ kind: "danger", title })
		})

		expect(screen.getAllByRole("alert")).toHaveLength(3)
		expect(screen.queryByText("a")).not.toBeInTheDocument()
	})

	it("removes a success toast after the auto close time", () => {
		render(<ToastViewport icons={icons} />)
		act(() => {
			pushToast({ kind: "success", title: "Tersimpan" })
		})

		act(() => {
			vi.advanceTimersByTime(TOAST_AUTO_CLOSE_MS)
		})
		expect(screen.getByRole("status")).toHaveClass("opacity-0")

		act(() => {
			vi.advanceTimersByTime(TOAST_FADE_MS)
		})
		expect(screen.queryByRole("status")).not.toBeInTheDocument()
	})

	it("keeps a danger toast on screen after the auto close time", () => {
		render(<ToastViewport icons={icons} />)
		act(() => {
			pushToast({ kind: "danger", title: "Gagal" })
		})

		act(() => {
			vi.advanceTimersByTime(TOAST_AUTO_CLOSE_MS * 5)
		})

		expect(screen.getByRole("alert")).toBeInTheDocument()
	})

	it("closes a toast from its Tutup pemberitahuan button", async () => {
		vi.useRealTimers()
		const user = userEvent.setup()
		render(<ToastViewport icons={icons} />)
		act(() => {
			pushToast({ kind: "danger", title: "Gagal" })
		})

		await user.click(screen.getByRole("button", { name: "Tutup pemberitahuan" }))

		await waitFor(() => expect(screen.queryByRole("alert")).not.toBeInTheDocument())
	})
})

const overlays = {
	dialog: (
		<Dialog isOpen title="Hapus incaran" closeIcon={icons.close}>
			Isi dialog
		</Dialog>
	),
	sheet: (
		<Sheet isOpen title="Cara menilai">
			Isi laci
		</Sheet>
	),
}

function Page(props: { overlay?: keyof typeof overlays }) {
	return (
		<>
			<main data-testid="halaman">Isi halaman</main>
			<ToastViewport icons={icons} />
			{props.overlay && overlays[props.overlay]}
		</>
	)
}

function expectReadableAbovePage(region: HTMLElement) {
	expect(screen.getByTestId("halaman")).toHaveAttribute("aria-hidden", "true")
	expect(region).not.toHaveAttribute("aria-hidden")
	expect(region.closest("[aria-hidden='true']")).toBeNull()
}

describe("ToastViewport above an open modal", () => {
	beforeEach(() => clearToasts())

	afterEach(() => clearToasts())

	it.each(["dialog", "sheet"] as const)(
		"announces a status and an alert that arrive while a %s is open",
		async (overlay) => {
			render(<Page overlay={overlay} />)
			await screen.findByRole("dialog")

			act(() => {
				pushToast({ kind: "success", title: "Tersimpan", text: "Incaran baru" })
				pushToast({ kind: "danger", title: "Gagal menyimpan" })
			})

			expect(screen.getByRole("status")).toHaveTextContent("Tersimpan")
			expect(screen.getByRole("status")).toHaveTextContent("Incaran baru")
			expect(screen.getByRole("alert")).toHaveTextContent("Gagal menyimpan")
			expectReadableAbovePage(screen.getByRole("status").parentElement as HTMLElement)
		},
	)

	it.each(["dialog", "sheet"] as const)(
		"keeps a toast that was already on screen readable when a %s opens",
		async (overlay) => {
			const view = render(<Page />)
			act(() => {
				pushToast({ kind: "info", title: "Maksimal 3 kecamatan" })
			})

			view.rerender(<Page overlay={overlay} />)
			await screen.findByRole("dialog")

			expect(screen.getByRole("status")).toHaveTextContent("Maksimal 3 kecamatan")
			expectReadableAbovePage(screen.getByRole("status").parentElement as HTMLElement)
		},
	)
})
