import { screen, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { renderInRouter } from "@web/test-utils/render-app"
import { afterEach, describe, expect, it } from "vitest"
import { SplitLayout } from "../split-layout.tsx"

afterEach(() => {
	document.documentElement.classList.remove("dark")
	localStorage.clear()
})

function layout(props: { brandLinked?: boolean; wide?: boolean } = {}) {
	return (
		<SplitLayout {...props} aside={<aside aria-label="panel kanan">panel</aside>}>
			<h1>Isi halaman</h1>
		</SplitLayout>
	)
}

describe("SplitLayout", () => {
	it("puts the stage in the main area with the aside beside it", async () => {
		renderInRouter(layout())
		const main = await screen.findByRole("main")
		expect(within(main).getByRole("heading", { level: 1, name: "Isi halaman" })).toBeInTheDocument()
		expect(screen.getByRole("complementary", { name: "panel kanan" })).toBeInTheDocument()
	})

	it("links the brand to the landing page when asked", async () => {
		renderInRouter(layout({ brandLinked: true }))
		expect(await screen.findByRole("link", { name: "PANDU, ke halaman depan" })).toHaveAttribute(
			"href",
			"/",
		)
	})

	it("shows a plain brand without a link otherwise", async () => {
		renderInRouter(layout())
		await screen.findByRole("main")
		expect(screen.queryByRole("link", { name: /PANDU/ })).toBeNull()
		expect(screen.getByText("PANDU")).toBeInTheDocument()
	})

	it("carries both logo versions so each theme shows its own", async () => {
		const { container } = { container: document.body }
		renderInRouter(layout())
		await screen.findByRole("main")
		const sources = [...container.querySelectorAll("img")].map((img) => img.getAttribute("src"))
		expect(sources).toEqual(["/logo-mark.png", "/logo-mark-gelap.png"])
		expect(container.querySelectorAll("img")[0]).toHaveClass("dark:hidden")
		expect(container.querySelectorAll("img")[1]).toHaveClass("hidden", "dark:block")
	})

	it("flips the theme with one icon button", async () => {
		const user = userEvent.setup()
		renderInRouter(layout())
		await user.click(await screen.findByRole("button", { name: "Ganti ke mode gelap" }))
		expect(document.documentElement).toHaveClass("dark")
		expect(screen.getByRole("button", { name: "Ganti ke mode terang" })).toBeInTheDocument()
	})

	it("keeps the default stage width and stacks below 1024 px", async () => {
		renderInRouter(layout())
		const main = await screen.findByRole("main")
		expect(main).toHaveClass("w-[min(400px,100%)]", "max-[1024px]:w-full")
		expect(main.parentElement?.parentElement).toHaveClass("max-[1024px]:flex-col")
	})

	it("lets the page widen the stage", async () => {
		renderInRouter(layout({ wide: true }))
		expect(await screen.findByRole("main")).toHaveClass("w-[min(500px,100%)]")
	})
})
