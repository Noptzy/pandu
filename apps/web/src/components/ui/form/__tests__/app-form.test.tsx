import { act, render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { afterEach, describe, expect, it, vi } from "vitest"
import { FormHarness } from "./form-harness.tsx"

afterEach(() => clearToasts())

const LONG_PASSWORD = "kata-sandi-panjang"

async function fill(user: ReturnType<typeof userEvent.setup>, email: string, password: string) {
	if (email) await user.type(screen.getByRole("textbox", { name: "Email" }), email)
	if (password) await user.type(screen.getByLabelText("Kata sandi"), password)
}

describe("useAppForm kit", () => {
	it("submits the typed values when the user presses Enter", async () => {
		const onSubmit = vi.fn()
		const user = userEvent.setup()
		render(<FormHarness onSubmit={onSubmit} />)
		await fill(user, "rani@kopisenja.id", LONG_PASSWORD)
		await user.keyboard("{Enter}")
		await waitFor(() => expect(onSubmit).toHaveBeenCalledTimes(1))
		expect(onSubmit).toHaveBeenCalledWith({ email: "rani@kopisenja.id", password: LONG_PASSWORD })
	})

	it("shows an error under each empty field, a summary toast, and focuses the first one", async () => {
		const onSubmit = vi.fn()
		const user = userEvent.setup()
		render(<FormHarness onSubmit={onSubmit} />)
		await user.click(screen.getByRole("button", { name: "Kirim" }))
		expect(await screen.findByText("Tulis emailmu dulu.")).toBeInTheDocument()
		expect(screen.getByText("Kata sandi minimal 12 karakter.")).toBeInTheDocument()
		expect(onSubmit).not.toHaveBeenCalled()
		expect(screen.getByRole("textbox", { name: "Email" })).toHaveFocus()
		expect(toastStore.get().items.map((item) => item.title)).toEqual(["Periksa 2 isian"])
	})

	it("validates a field when the user leaves it", async () => {
		const user = userEvent.setup()
		render(<FormHarness onSubmit={vi.fn()} />)
		await user.type(screen.getByLabelText("Kata sandi"), "pendek")
		await user.tab()
		expect(await screen.findByText("Kata sandi minimal 12 karakter.")).toBeInTheDocument()
	})

	it("reveals the password only through the eye button and masks it again on submit", async () => {
		const user = userEvent.setup()
		render(<FormHarness onSubmit={vi.fn()} />)
		const password = screen.getByLabelText("Kata sandi")
		expect(password).toHaveAttribute("type", "password")
		await user.click(screen.getByRole("button", { name: "Tampilkan kata sandi" }))
		expect(password).toHaveAttribute("type", "text")
		expect(screen.getByRole("button", { name: "Sembunyikan kata sandi" })).toHaveAttribute(
			"aria-pressed",
			"true",
		)
		await fill(user, "rani@kopisenja.id", LONG_PASSWORD)
		await user.click(screen.getByRole("button", { name: "Kirim" }))
		await waitFor(() => expect(password).toHaveAttribute("type", "password"))
	})

	it("puts server field errors under their fields and the general message in an alert", async () => {
		const user = userEvent.setup()
		render(
			<FormHarness
				onSubmit={vi.fn()}
				serverFeedback={{
					fields: { email: "Email ini sudah terdaftar. Coba masuk." },
					message: "Layanan sedang bermasalah.",
				}}
			/>,
		)
		await fill(user, "rani@kopisenja.id", LONG_PASSWORD)
		await user.click(screen.getByRole("button", { name: "Kirim" }))
		expect(await screen.findByText("Email ini sudah terdaftar. Coba masuk.")).toBeInTheDocument()
		expect(screen.getByRole("alert")).toHaveTextContent("Layanan sedang bermasalah.")
		expect(screen.getByRole("textbox", { name: "Email" })).toHaveFocus()
	})

	it("clears a server error as soon as the user edits that field", async () => {
		const user = userEvent.setup()
		render(
			<FormHarness
				onSubmit={vi.fn()}
				serverFeedback={{
					fields: { email: "Email ini sudah terdaftar. Coba masuk." },
					message: null,
				}}
			/>,
		)
		await fill(user, "rani@kopisenja.id", LONG_PASSWORD)
		await user.click(screen.getByRole("button", { name: "Kirim" }))
		await screen.findByText("Email ini sudah terdaftar. Coba masuk.")
		await user.type(screen.getByRole("textbox", { name: "Email" }), "x")
		await waitFor(() =>
			expect(screen.queryByText("Email ini sudah terdaftar. Coba masuk.")).toBeNull(),
		)
	})

	it("blocks a second submit while the first is still running", async () => {
		let release: () => void = () => undefined
		const onSubmit = vi.fn(() => new Promise<void>((resolve) => (release = resolve)))
		const user = userEvent.setup()
		render(<FormHarness onSubmit={onSubmit} />)
		await fill(user, "rani@kopisenja.id", LONG_PASSWORD)
		await user.click(screen.getByRole("button", { name: "Kirim" }))
		await user.click(screen.getByRole("button", { name: "Kirim" }))
		await user.keyboard("{Enter}")
		expect(onSubmit).toHaveBeenCalledTimes(1)
		expect(screen.getByRole("button", { name: "Kirim" })).toHaveAttribute("data-pending", "true")
		await act(async () => release())
		await waitFor(() =>
			expect(screen.getByRole("button", { name: "Kirim" })).not.toHaveAttribute(
				"data-pending",
				"true",
			),
		)
	})
})
