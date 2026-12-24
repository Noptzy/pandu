import { screen } from "@testing-library/react"
import { StepForm } from "@web/components/ui/form"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { useWelcomeActions } from "@web/routes/_authenticated/sambutan/_hooks/use-welcome-actions.ts"
import {
	patchWelcome,
	resetWelcome,
	welcomeStore,
} from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { renderPart } from "@web/test-utils/render-part"
import { act, type ReactElement } from "react"
import { afterEach, beforeEach, describe, expect, it } from "vitest"
import { WelcomeActions } from "../welcome-actions.tsx"

setupApiServer()
beforeEach(resetWelcome)
afterEach(clearToasts)

function Harness(): ReactElement {
	const actions = useWelcomeActions()
	return (
		<StepForm onSubmit={actions.next}>
			<p>siap</p>
			<WelcomeActions />
		</StepForm>
	)
}

async function mount() {
	return renderPart(<Harness />, "siap")
}

describe("WelcomeActions", { timeout: 20_000 }, () => {
	it("has no back button on the first step and says Lanjut", async () => {
		await mount()
		expect(screen.queryByRole("button", { name: "Kembali" })).toBeNull()
		expect(screen.getByRole("button", { name: "Lanjut" })).toBeInTheDocument()
	})

	it("refuses to go on without an answer and says what is missing", async () => {
		const { user } = await mount()
		await user.click(screen.getByRole("button", { name: "Lanjut" }))
		expect(welcomeStore.get().step).toBe(0)
		expect(welcomeStore.get().errors.stage).toBe("Pilih salah satu dari tiga pilihan")
		expect(toastStore.get().items).toMatchObject([{ kind: "danger", title: "Pilih tahap usahamu" }])
	})

	it("asks for the kecamatan of a running business", async () => {
		const { user } = await mount()
		patchWelcome({ stage: "jalan" })
		await user.click(screen.getByRole("button", { name: "Lanjut" }))
		expect(toastStore.get().items[0]?.title).toBe("Pilih kecamatan")
		expect(welcomeStore.get().step).toBe(0)
	})

	it("moves forward and back and relabels the button on the way", async () => {
		const { user } = await mount()
		patchWelcome({ stage: "baru", fnbType: "kopi" })
		await user.click(screen.getByRole("button", { name: "Lanjut" }))
		expect(welcomeStore.get().step).toBe(1)
		expect(screen.getByRole("button", { name: "Kembali" })).toBeInTheDocument()
		await user.click(screen.getByRole("button", { name: "Lanjut" }))
		expect(screen.getByRole("button", { name: "Lihat hasil" })).toBeInTheDocument()
		await user.click(screen.getByRole("button", { name: "Lihat hasil" }))
		expect(screen.getByRole("button", { name: "Mulai pakai PANDU" })).toBeInTheDocument()
		await user.click(screen.getByRole("button", { name: "Kembali" }))
		expect(welcomeStore.get().step).toBe(2)
	})

	it("blocks both buttons while the answers are being saved", async () => {
		await mount()
		patchWelcome({ step: 3, submitting: true })
		expect(await screen.findByRole("button", { name: "Mulai pakai PANDU" })).toHaveAttribute(
			"data-pending",
			"true",
		)
		expect(screen.getByRole("button", { name: "Kembali" })).toBeDisabled()
		act(() => patchWelcome({ submitting: false }))
	})
})
