import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { assistantActions, assistantStore } from "../assistant-store.ts"
import { useComposer } from "../use-composer.ts"

function Probe(props: { send: (text: string) => boolean; busy?: boolean }) {
	const composer = useComposer(props.send, props.busy ?? false)
	return (
		<>
			<textarea
				aria-label="tulis"
				value={composer.draft}
				onChange={(event) => composer.write(event.target.value)}
				onKeyDown={composer.onKeyDown}
				onFocus={composer.onFocus}
				onBlur={composer.onBlur}
			/>
			<output>{String(composer.canPress)}</output>
		</>
	)
}

beforeEach(() => assistantActions.clear())

function setup(accepts = true, busy = false) {
	const send = vi.fn(() => accepts)
	render(<Probe send={send} busy={busy} />)
	return { send, user: userEvent.setup(), input: screen.getByRole("textbox") }
}

describe("useComposer", () => {
	it("mengirim dengan Enter lalu mengosongkan isian", async () => {
		const { send, user, input } = setup()
		await user.type(input, "halo{Enter}")
		expect(send).toHaveBeenCalledWith("halo")
		expect(input).toHaveValue("")
	})

	it("membuat baris baru dengan Shift+Enter", async () => {
		const { send, user, input } = setup()
		await user.type(input, "satu{Shift>}{Enter}{/Shift}dua")
		expect(send).not.toHaveBeenCalled()
		expect(input).toHaveValue("satu\ndua")
	})

	it("menyimpan tulisan bila kiriman ditolak", async () => {
		const { user, input } = setup(false)
		await user.type(input, "tunggu{Enter}")
		expect(input).toHaveValue("tunggu")
	})

	it("menahan Enter selama asisten menjawab, tulisan tetap ada", async () => {
		const { send, user, input } = setup(true, true)
		await user.type(input, "halo{Enter}")
		expect(send).not.toHaveBeenCalled()
		expect(input).toHaveValue("halo")
	})

	it("tidak menyalakan tombol untuk spasi saja", async () => {
		const { user, input } = setup()
		await user.type(input, "   ")
		expect(screen.getByRole("status")).toHaveTextContent("false")
	})

	it("memberi tahu wajah asisten saat kotak difokus", async () => {
		const { user, input } = setup()
		await user.click(input)
		expect(assistantStore.get().listening).toBe(true)
		await user.tab()
		expect(assistantStore.get().listening).toBe(false)
	})
})
