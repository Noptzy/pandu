import { fireEvent, render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import type { ComponentProps } from "react"
import { describe, expect, it, vi } from "vitest"
import { ScrollLog } from "../scroll-log.tsx"

const base = {
	label: "Percakapan",
	jumpLabel: "Ke bagian paling bawah",
	startedKey: 0,
	openedKey: 0,
	isBusy: false,
	isResting: false,
}

function sized(area: Element, scrollTop: number) {
	Object.defineProperties(area, {
		scrollHeight: { value: 2000, configurable: true },
		clientHeight: { value: 500, configurable: true },
	})
	area.scrollTop = scrollTop
	const scrollTo = vi.fn()
	Object.assign(area, { scrollTo })
	return scrollTo
}

function show(changes: Partial<ComponentProps<typeof ScrollLog>> = {}) {
	const view = render(
		<ScrollLog {...base} {...changes}>
			isi
		</ScrollLog>,
	)
	const area = view.container.querySelector("[data-scroll-area]")
	if (!area) throw new Error("area gulir tidak ada")
	return { ...view, area }
}

const jump = () => screen.queryByRole("button", { name: "Ke bagian paling bawah" })

describe("ScrollLog", () => {
	it("menawarkan lompat ke bawah hanya saat jauh dari akhir", async () => {
		const { area } = show()
		const scrollTo = sized(area, 200)
		fireEvent.scroll(area)
		await userEvent.click(jump() as HTMLElement)
		expect(scrollTo).toHaveBeenCalledWith(expect.objectContaining({ top: 2000 }))
		sized(area, 1450)
		fireEvent.scroll(area)
		expect(jump()).toBeNull()
	})

	it("menggulir ke akhir saat pertanyaan baru dikirim", () => {
		const { area, rerender } = show()
		const scrollTo = sized(area, 0)
		rerender(
			<ScrollLog {...base} startedKey={1}>
				isi
			</ScrollLog>,
		)
		expect(scrollTo).toHaveBeenCalledWith(expect.objectContaining({ top: 2000 }))
	})

	it("menandai percakapan yang sedang dijawab", () => {
		show({ isBusy: true })
		expect(screen.getByRole("log", { name: "Percakapan" })).toHaveAttribute("aria-busy", "true")
	})

	it("tidak menggulir saat layar masih kosong", () => {
		const { area } = show({ isResting: true })
		expect(area).toHaveClass("flex-none", "overflow-visible")
	})
})
