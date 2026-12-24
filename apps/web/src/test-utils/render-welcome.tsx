import { screen, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import type { SessionData } from "@web/libs/api"
import { resetWelcome } from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { HttpResponse } from "msw"
import { FRESH_SESSION, ONBOARDED_SESSION, SAVED_BUSINESS } from "./auth-fixtures.ts"
import { mockSession, recordBodies } from "./auth-server.ts"
import { renderAt } from "./render-app.tsx"
import { mockThirtyAreas } from "./sambutan-fixtures.ts"

export const WELCOME_TIMEOUT_MS = 10_000

export const STEP_HEADINGS = [
	"Usahamu sekarang di tahap mana?",
	"Usaha F&B apa yang kamu jalankan?",
	"Siapa pelangganmu, dan berapa kisaran harganya?",
	"Peta sudah disesuaikan untuk usahamu",
] as const

export function heading(index: 0 | 1 | 2 | 3) {
	return screen.findByRole(
		"heading",
		{ level: 1, name: STEP_HEADINGS[index] },
		{ timeout: WELCOME_TIMEOUT_MS },
	)
}

export async function openWelcome(session: SessionData = FRESH_SESSION) {
	resetWelcome()
	mockSession(session)
	mockThirtyAreas()
	const router = renderAt("/sambutan")
	const user = userEvent.setup()
	await heading(0)
	return { router, user }
}

export function recordSave() {
	return recordBodies("put", "/api/business", () => {
		mockSession(ONBOARDED_SESSION)
		return HttpResponse.json({ data: SAVED_BUSINESS })
	})
}

type User = ReturnType<typeof userEvent.setup>

export async function chooseDistrict(user: User, name: string) {
	await user.click(await screen.findByRole("button", { name: /Kecamatan lokasi usahamu/ }))
	await user.click(within(await screen.findByRole("listbox")).getByRole("option", { name }))
}

export function next(
	user: User,
	name: string | RegExp = /^(Lanjut|Lihat hasil|Mulai pakai PANDU)$/,
) {
	return user.click(screen.getByRole("button", { name }))
}

export async function walkToSummary(user: User, stage: RegExp, fnb: string) {
	await user.click(screen.getByRole("radio", { name: stage }))
	return { fnb }
}
