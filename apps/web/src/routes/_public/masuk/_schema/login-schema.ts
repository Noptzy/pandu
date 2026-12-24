import type { LoginPayload } from "@web/libs/api"
import { emailSchema, existingPasswordSchema } from "@web/routes/_public/_schema/auth-fields.ts"
import { z } from "zod"

export const loginSchema = z.object({ email: emailSchema, password: existingPasswordSchema })

export type LoginValues = z.input<typeof loginSchema>

export const EMPTY_LOGIN: LoginValues = { email: "", password: "" }

export function toLoginPayload(values: LoginValues): LoginPayload {
	return { email: values.email.trim(), password: values.password }
}
