import { render, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import type { MethodProfile } from "@web/components/features/area/method-content.ts"
import { METHOD_FAQ } from "@web/routes/peta/_constants/faq.ts"
import { useState } from "react"
import { afterEach, describe, expect, it, vi } from "vitest"
import { MethodDrawer } from "../method-drawer.tsx"

afterEach(() => document.documentElement.classList.remove("dark"))

function Host(props: { profile?: MethodProfile }) {
	const [open, setOpen] = useState(false)

	return (
		<>
			<button type="button" onClick={() => setOpen(true)}>
				Cara menilai
			</button>
			<MethodDrawer open={open} onOpenChange={setOpen} profile={props.profile ?? "kopi"} />
		</>
	)
}

async function openDrawer(profile?: MethodProfile) {
	const user = userEvent.setup()
	render(<Host profile={profile} />)
	const opener = screen.getByRole("button", { name: "Cara menilai" })
	await user.click(opener)
	const dialog = await screen.findByRole("dialog", { name: "Cara PANDU menilai area" })
	return { user, opener, dialog, inside: within(dialog) }
}

function question(index: number): string {
	return METHOD_FAQ[index]?.question ?? ""
}

describe.each(["light", "dark"])("MethodDrawer in %s mode", (mode) => {
	it("opens with all four parts of the explanation", async () => {
		document.documentElement.classList.toggle("dark", mode === "dark")

		const { inside } = await openDrawer()

		for (const heading of [
			"Bobot bawaan kedai kopi",
			"Asisten bekerja, kamu yang memutuskan",
			"Data dan privasi",
			"Pertanyaan yang sering muncul",
		]) {
			expect(inside.getByRole("heading", { level: 3, name: heading })).toBeVisible()
		}
	})
})

describe("MethodDrawer", () => {
	it("stays out of the document while closed", () => {
		render(<MethodDrawer open={false} onOpenChange={vi.fn()} profile="kopi" />)

		expect(screen.queryByRole("dialog")).not.toBeInTheDocument()
	})

	it("hides the page behind it and says the score is a formula, not AI", async () => {
		const { inside } = await openDrawer()

		expect(screen.queryByRole("button", { name: "Cara menilai" })).not.toBeInTheDocument()
		expect(inside.getByRole("heading", { level: 2 })).toHaveTextContent("Cara PANDU menilai area")
		expect(inside.getByText(/dihitung rumus, bukan AI/)).toBeVisible()
	})

	it("shows the coffee weights with total, names and numbers in order", async () => {
		const { inside } = await openDrawer("kopi")

		expect(inside.getByText("Total 100")).toBeVisible()
		for (const name of ["Permintaan", "Kecocokan pelanggan", "Persaingan", "Akses"]) {
			expect(inside.getByText(name)).toBeVisible()
		}
		const numbers = inside.getAllByText(/^(20|15|10)$/).map((node) => node.textContent)
		expect(numbers).toEqual(["20", "20", "20", "15", "15", "10"])
	})

	it("explains the four verdict tiers", async () => {
		const { inside } = await openDrawer()

		for (const text of [
			"80 ke atas: sangat potensial",
			"65 ke atas: potensial",
			"50 ke atas: perlu cek lapangan",
			"di bawah 50: kurang potensial",
		]) {
			expect(inside.getByText(text)).toBeVisible()
		}
	})

	it("credits sources and licences and promises privacy without an account", async () => {
		const { inside } = await openDrawer()

		expect(inside.getByText(/OpenStreetMap dan Overture Maps, penduduk dari BPS/)).toBeVisible()
		expect(inside.getByText(/Tanpa akun, PANDU tidak mengumpulkan data pribadimu/)).toBeVisible()
		expect(inside.getByText(/yang disimpan hanya nama, email, profil usaha/)).toBeVisible()
		expect(inside.getByText(/OpenStreetMap \(ODbL\) dan Overture Maps Foundation/)).toBeVisible()
	})

	it("lists the FAQ collapsed and opens answers one by one", async () => {
		const { user, inside } = await openDrawer()

		for (const item of METHOD_FAQ) {
			const button = inside.getByRole("button", { name: item.question })
			expect(button).toHaveAttribute("aria-expanded", "false")
		}
		await user.click(inside.getByRole("button", { name: question(0) }))

		expect(inside.getByRole("region", { name: question(0) })).toHaveTextContent(
			METHOD_FAQ[0]?.answer ?? "",
		)
		expect(inside.getByRole("button", { name: question(1) })).toHaveAttribute(
			"aria-expanded",
			"false",
		)
	})

	it("closes on Escape and returns focus to the Cara menilai button", async () => {
		const { user, opener } = await openDrawer()

		await user.keyboard("{Escape}")

		await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument())
		await waitFor(() => expect(opener).toHaveFocus())
	})

	it("closes from the Tutup button and returns focus to the opener", async () => {
		const { user, opener } = await openDrawer()

		await user.click(screen.getByRole("button", { name: "Tutup" }))

		await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument())
		await waitFor(() => expect(opener).toHaveFocus())
	})

	it("never lets Tab leave the drawer", async () => {
		const { user, dialog } = await openDrawer()

		for (let step = 0; step < METHOD_FAQ.length + 4; step += 1) {
			await user.tab()
			expect(dialog).toContainElement(document.activeElement as HTMLElement)
		}
	})

	it("starts with every FAQ answer closed after being closed and reopened", async () => {
		const first = await openDrawer()
		await first.user.click(first.inside.getByRole("button", { name: question(0) }))
		await first.user.keyboard("{Escape}")
		await waitFor(() => expect(screen.queryByRole("dialog")).not.toBeInTheDocument())

		await first.user.click(first.opener)

		const reopened = within(await screen.findByRole("dialog"))
		expect(reopened.getByRole("button", { name: question(0) })).toHaveAttribute(
			"aria-expanded",
			"false",
		)
	})

	it("titles the weights after the eatery and follows a profile change while open", async () => {
		const { rerender } = render(<MethodDrawer open onOpenChange={vi.fn()} profile="kopi" />)
		expect(await screen.findByText("Bobot bawaan kedai kopi")).toBeVisible()

		rerender(<MethodDrawer open onOpenChange={vi.fn()} profile="makan" />)

		expect(await screen.findByText("Bobot bawaan warung makan")).toBeVisible()
		expect(screen.queryByText("Bobot bawaan kedai kopi")).not.toBeInTheDocument()
	})

	it("fills a 375 px phone from the right with no sideways scroll", async () => {
		window.innerWidth = 375

		const { dialog, inside } = await openDrawer()

		const modal = dialog.parentElement as HTMLElement
		expect(modal).toHaveClass("h-full", "w-[min(540px,100%)]")
		expect(dialog).toHaveClass("min-w-0")
		const body = inside.getByText(/dihitung rumus/).parentElement as HTMLElement
		expect(body).toHaveClass("overflow-x-hidden", "max-[900px]:px-4", "[overflow-wrap:anywhere]")
	})
})
