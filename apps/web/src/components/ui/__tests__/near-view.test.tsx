import { act, render, screen } from "@testing-library/react"
import { afterEach, describe, expect, it, vi } from "vitest"
import { NearView } from "../near-view.tsx"

afterEach(() => vi.unstubAllGlobals())

function stubObserver() {
	const seen: { notify: (isIntersecting: boolean) => void; root: unknown }[] = []
	const disconnect = vi.fn()
	vi.stubGlobal(
		"IntersectionObserver",
		class {
			observe = vi.fn()
			disconnect = disconnect
			constructor(callback: (entries: object[]) => void, options: { root: unknown }) {
				seen.push({
					notify: (isIntersecting) => callback([{ isIntersecting }]),
					root: options.root,
				})
			}
		},
	)
	return { seen, disconnect }
}

describe("NearView", () => {
	it("memasang isi hanya saat mendekati layar, dihitung dari area gulir terdekat", () => {
		const { seen, disconnect } = stubObserver()
		const { unmount } = render(
			<div data-scroll-area="" data-testid="gulir">
				<NearView>peta</NearView>
			</div>,
		)
		expect(screen.queryByText("peta")).toBeNull()
		expect(seen[0]?.root).toBe(screen.getByTestId("gulir"))
		act(() => seen[0]?.notify(true))
		expect(screen.getByText("peta")).toBeInTheDocument()
		act(() => seen[0]?.notify(false))
		expect(screen.queryByText("peta")).toBeNull()
		unmount()
		expect(disconnect).toHaveBeenCalledOnce()
	})

	it("langsung menampilkan isi di peramban tanpa pengamat", () => {
		vi.stubGlobal("IntersectionObserver", undefined)
		render(<NearView>peta</NearView>)
		expect(screen.getByText("peta")).toBeInTheDocument()
	})
})
