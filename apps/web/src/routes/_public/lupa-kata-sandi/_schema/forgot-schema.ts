import { emailSchema } from "@web/routes/_public/_schema/auth-fields.ts"
import { z } from "zod"

export const forgotSchema = z.object({ email: emailSchema })

export const FORGOT_FIELDS = ["email"] as const
