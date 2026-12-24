import { screen, waitFor } from "@testing-library/react"
import type { UserEvent } from "@testing-library/user-event"
import type { SessionData } from "@web/libs/api"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures.ts"
import { HttpResponse } from "msw"
import { expect } from "vitest"

export const MAP_MOCK = "@web/components/features/map/__tests__/fake-maplibre.ts"
export const STRONG_PASSWORD = "kata-sandi-panjang"
export const EMAIL = "rani@kopisenja.id"

export function sessionResponse(session: SessionData = ONBOARDED_SESSION, status = 200): Response {
	return HttpResponse.json({ data: session }, { status })
}

export function emailBox(): HTMLElement {
	return screen.getByRole("textbox", { name: "Email" })
}

export function passwordBox(): HTMLElement {
	return screen.getByLabelText("Kata sandi")
}

export async function fillLoginEmail(user: UserEvent, value = EMAIL): Promise<void> {
	await user.type(await screen.findByRole("textbox", { name: "Email" }), value)
}

export const REGISTER_VALUES = {
	name: "Rani Lestari",
	email: EMAIL,
	password: STRONG_PASSWORD,
	businessName: "Kopi Senja",
}

export function createdResponse(session: SessionData): Response {
	return HttpResponse.json({ data: session }, { status: 201 })
}

export async function fillAccount(
	user: UserEvent,
	values: { name: string; email: string; password: string } = REGISTER_VALUES,
): Promise<void> {
	await user.type(await screen.findByRole("textbox", { name: "Nama kamu" }), values.name)
	await user.type(screen.getByRole("textbox", { name: "Email" }), values.email)
	await user.type(passwordBox(), values.password)
}

export async function goToBusinessStep(
	user: UserEvent,
	values: { name: string; email: string; password: string } = REGISTER_VALUES,
): Promise<void> {
	await fillAccount(user, values)
	await user.keyboard("{Enter}")
	await screen.findByRole("textbox", { name: "Nama usaha" })
}

export async function submitBusiness(user: UserEvent, businessName = REGISTER_VALUES.businessName) {
	await user.type(screen.getByRole("textbox", { name: "Nama usaha" }), businessName)
	await user.click(screen.getByRole("checkbox", { name: /Aku setuju/ }))
	await user.click(screen.getByRole("button", { name: "Buat akun" }))
}

export async function expectWelcome(router: {
	state: { location: { pathname: string } }
}): Promise<void> {
	await waitFor(() => expect(router.state.location.pathname).toBe("/sambutan"), { timeout: 10_000 })
	await screen.findByRole(
		"heading",
		{ level: 1, name: "Usahamu sekarang di tahap mana?" },
		{ timeout: 10_000 },
	)
}
