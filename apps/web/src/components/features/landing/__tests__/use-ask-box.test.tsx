import { act, screen } from "@testing-library/react"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import type { FormEvent, KeyboardEvent } from "react"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { ASK_MAX_LENGTH } from "../ask-question.ts"
import { landingActions } from "../landing-store.ts"
import { useAskBox } from "../use-ask-box.ts"

let view: ReturnType<typeof useAskBox>

function Probe() {
	view = useAskBox()
	return <p>siap</p>
}

async function mount() {
	const router = renderInRouter(<Probe />)
	await screen.findByText("siap")
	return vi.spyOn(router, "navigate").mockResolvedValue(undefined)
}

const press = (key: string, extra: { shiftKey?: boolean; isComposing?: boolean } = {}) => {
	const event = {
		key,
		shiftKey: extra.shiftKey ?? false,
		nativeEvent: { isComposing: extra.isComposing ?? false },
		preventDefault: vi.fn(),
	}
	act(() => view.pressKey(event as unknown as KeyboardEvent))
	return event
}

const submit = () => act(() => view.submit({ preventDefault: vi.fn() } as unknown as FormEvent))

beforeEach(() => landingActions.reset())

describe("useAskBox", () => {
	it("tidak mengirim saat kosong atau hanya spasi", async () => {
		const navigate = await mount()
		expect(view.canSend).toBe(false)
		submit()
		act(() => view.write("  \n\t "))
		expect(view.canSend).toBe(false)
		press("Enter")
		expect(navigate).not.toHaveBeenCalled()
	})

	it("membuka peta dengan pertanyaan yang sudah dirapikan", async () => {
		const navigate = await mount()
		act(() => view.write("  kedai kopi dekat kampus  "))
		submit()
		expect(navigate).toHaveBeenCalledWith({
			to: "/peta",
			search: { tanya: "kedai kopi dekat kampus" },
		})
	})

	it("memotong pertanyaan yang terlalu panjang dan meneruskan karakter khusus", async () => {
		const navigate = await mount()
		act(() => view.write("x".repeat(ASK_MAX_LENGTH + 200)))
		submit()
		expect(navigate).toHaveBeenLastCalledWith({
			to: "/peta",
			search: { tanya: "x".repeat(ASK_MAX_LENGTH) },
		})
		const odd = `kopi & susu? 100% #1 "a" <b> é 🍜`
		act(() => view.write(odd))
		submit()
		expect(navigate).toHaveBeenLastCalledWith({ to: "/peta", search: { tanya: odd } })
	})

	it("mengirim dengan Enter, bukan Shift+Enter atau saat menyusun huruf", async () => {
		const navigate = await mount()
		act(() => view.write("kopi"))
		press("Enter", { shiftKey: true })
		press("Enter", { isComposing: true })
		press("a")
		expect(navigate).not.toHaveBeenCalled()
		expect(press("Enter").preventDefault).toHaveBeenCalled()
		expect(navigate).toHaveBeenCalledTimes(1)
	})

	it("membuat wajah asisten mendengarkan selama kotak difokus", async () => {
		await mount()
		expect(view.orbProps.state).toBe("idle")
		act(() => view.focus())
		expect(view.orbProps.state).toBe("listening")
		act(() => view.blur())
		expect(view.orbProps.state).toBe("idle")
	})
})
