import { businessNameSchema } from "@web/routes/_public/_schema/auth-fields.ts"
import { z } from "zod"

export const profileSchema = z.object({ name: businessNameSchema })

export const PROFILE_FIELDS = ["name"] as const

export const deleteSchema = z.object({ confirmName: z.string() })

export const DELETE_FIELDS = ["confirmName"] as const

export const EMPTY_DELETE = { confirmName: "" }

export function matchesBusinessName(typed: string, businessName: string): boolean {
	return businessName !== "" && typed.trim() === businessName.trim()
}
