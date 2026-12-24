import type { RegisterPayload } from "@web/libs/api"
import {
	agreementSchema,
	businessNameSchema,
	emailSchema,
	newPasswordSchema,
	personNameSchema,
} from "@web/routes/_public/_schema/auth-fields.ts"
import { z } from "zod"

export const accountSchema = z.object({
	name: personNameSchema,
	email: emailSchema,
	password: newPasswordSchema,
})

export const businessSchema = z.object({
	businessName: businessNameSchema,
	agreed: agreementSchema,
})

export type AccountValues = z.input<typeof accountSchema>
export type BusinessValues = z.input<typeof businessSchema>

export const EMPTY_ACCOUNT: AccountValues = { name: "", email: "", password: "" }

export const EMPTY_BUSINESS: BusinessValues = { businessName: "", agreed: false }

export const ACCOUNT_FIELDS = ["name", "email", "password"] as const
export const BUSINESS_FIELDS = ["businessName", "agreed"] as const

export type AccountField = (typeof ACCOUNT_FIELDS)[number]

export function toRegisterPayload(
	account: AccountValues,
	business: BusinessValues,
): RegisterPayload {
	return {
		name: account.name.trim(),
		email: account.email.trim(),
		password: account.password,
		businessName: business.businessName.trim(),
	}
}
