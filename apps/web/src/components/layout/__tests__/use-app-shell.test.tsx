import { act, cleanup, screen, waitFor } from "@testing-library/react"
import { afterEach, beforeEach, describe, expect, it } from "vitest"
import { NAV_ITEMS } from "../nav-items.ts"
import { useAppShell } from "../use-app-shell.ts"
import { renderAtPath } from "./render-at-path.tsx"

function Probe() {
	const view = useAppShell()
	return (
		<p data-testid="view">
			{view.activeKey ?? "none"}|{view.items.length}|{view.title ?? "-"}
		</p>
	)
}

describe("useAppShell", () => {
	beforeEach(() => {
		document.title = "Awal"
	})

	afterEach(() => {
		document.title = "Awal"
	})

	it("returns the menu items and the page title", async () => {
		renderAtPath(<Probe />, "/app/ringkasan")
		expect(await screen.findByTestId("view")).toHaveTextContent(
			`ringkasan|${NAV_ITEMS.length}|Ringkasan`,
		)
	})

	it.each([
		["/app/ringkasan", "ringkasan"],
		["/app/peta", "peta"],
		["/app/produksi", "produksi"],
		["/app/chat", "chat"],
		["/app/pengaturan", "pengaturan"],
		["/app/peta/12", "peta"],
	])("finds the active page for %s", async (url, key) => {
		renderAtPath(<Probe />, url)
		expect(await screen.findByTestId("view")).toHaveTextContent(`${key}|`)
	})

	it("has no active page outside the dashboard", async () => {
		renderAtPath(<Probe />, "/masuk")
		expect(await screen.findByTestId("view")).toHaveTextContent("none|")
		expect(document.title).toBe("Awal")
	})

	it("names the browser tab after the page", async () => {
		renderAtPath(<Probe />, "/app/produksi")
		await waitFor(() => expect(document.title).toBe("Produksi · PANDU"))
	})

	it("follows the router to the next page", async () => {
		const router = renderAtPath(<Probe />, "/app/ringkasan")
		await screen.findByTestId("view")
		await act(() => router.navigate({ to: "/app/chat" }))
		expect(screen.getByTestId("view")).toHaveTextContent("chat|")
		await waitFor(() => expect(document.title).toBe("Chat · PANDU"))
	})

	it("puts the old tab name back when the shell goes away", async () => {
		renderAtPath(<Probe />, "/app/peta")
		await waitFor(() => expect(document.title).toBe("Peta · PANDU"))
		cleanup()
		expect(document.title).toBe("Awal")
	})
})
