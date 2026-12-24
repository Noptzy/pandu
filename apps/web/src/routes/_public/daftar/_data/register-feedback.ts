import type { ServerFeedback } from "@web/components/ui/form"
import { toUserMessage } from "@web/libs/api"
import { authFeedback } from "@web/libs/auth"
import { ACCOUNT_FIELDS, type AccountField } from "../_schema/register-schema.ts"

export type RegisterFeedback = {
	account: ServerFeedback
	business: ServerFeedback
	firstAccountField: AccountField | null
}

function isAccountField(name: string): name is AccountField {
	return ACCOUNT_FIELDS.some((field) => field === name)
}

export function splitRegisterFeedback(error: unknown): RegisterFeedback {
	const { fields, message } = authFeedback(error)
	const accountFields: Record<string, string> = {}
	for (const [name, text] of Object.entries(fields)) {
		if (isAccountField(name)) accountFields[name] = text
	}
	const firstAccountField = ACCOUNT_FIELDS.find((name) => accountFields[name]) ?? null
	const businessName = fields.businessName
	const recognised = firstAccountField !== null || Boolean(businessName)
	return {
		account: { fields: accountFields, message: null },
		business: {
			fields: businessName ? { businessName } : {},
			message: recognised ? message : (message ?? toUserMessage(error)),
		},
		firstAccountField,
	}
}
