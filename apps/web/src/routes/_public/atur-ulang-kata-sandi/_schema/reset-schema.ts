import { newPasswordSchema } from "@web/routes/_public/_schema/auth-fields.ts"
import { z } from "zod"

export const resetSchema = z.object({ password: newPasswordSchema })

export const RESET_FIELDS = ["password"] as const

export const EMPTY_RESET = { password: "" }
