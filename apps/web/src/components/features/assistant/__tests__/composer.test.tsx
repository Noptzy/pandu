import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { MESSAGE_MAX_LENGTH } from "../assistant-copy.ts"
import { assistantActions } from "../assistant-store.ts"
import { Composer } from "../composer.tsx"
import { useComposer } from "../use-composer.ts"

type ProbeProps = { send: (text: string) => boolean; busy?: boolean; focusOnOpen?: boolean }

function Probe(props: ProbeProps) {
	const composer = useComposer(props.send, props.busy ?? false)
	return <Composer composer={composer} placeholder="Tanya" focusOnOpen={props.focusOnOpen} />
}

beforeEach(() => assistantActions.clear())

const input = () => screen.getByRole("textbox", { name: "Tulis pertanyaan untuk asisten" })

describe("Composer", () => {
	it("mengirim lewat tombol setelah ada tulisan", async () => {
		const send = vi.fn(() => true)
		render(<Probe send={send} />)
		const user = userEvent.setup()
		const button = screen.getByRole("button", { name: "Kirim" })
		expect(button).toBeDisabled()
		expect(input()).toHaveAttribute("maxlength", String(MESSAGE_MAX_LENGTH))
		await user.type(input(), "halo")
		await user.click(button)
		expect(send).toHaveBeenCalledWith("halo")
	})

	it("mengganti tombol kirim menjadi hentikan selama menjawab", () => {
		render(<Probe send={() => true} busy />)
		expect(screen.getByRole("button", { name: "Hentikan jawaban" })).toBeEnabled()
	})

	it("siap ditulis hanya bila diminta", () => {
		const { unmount } = render(<Probe send={() => true} />)
		expect(input()).not.toHaveFocus()
		unmount()
		render(<Probe send={() => true} focusOnOpen />)
		expect(input()).toHaveFocus()
	})
})
