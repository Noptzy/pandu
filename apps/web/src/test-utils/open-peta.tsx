import { screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { FakeMap } from "@web/components/features/map/__tests__/fake-maplibre.ts"
import { expect } from "vitest"
import { renderPeta } from "./render-peta.tsx"

const LOAD_MS = 15_000

export async function openPeta(url = "/peta") {
	const view = renderPeta(url)
	const list = await screen.findByRole("listbox", {}, { timeout: LOAD_MS })
	await waitFor(() => expect(FakeMap.instances.length).toBeGreaterThan(0))
	return { ...view, list, user: userEvent.setup() }
}

export function searchOf(router: { state: { location: { search: unknown } } }) {
	return JSON.parse(JSON.stringify(router.state.location.search))
}
