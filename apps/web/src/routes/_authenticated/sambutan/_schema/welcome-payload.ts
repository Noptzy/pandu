import type { BusinessPayload } from "@web/libs/api"
import { z } from "zod"
import {
	AREA_COUNT,
	CUSTOMER,
	FNB_TYPE,
	PRICE_RANGE,
	STAGE,
	type WelcomeAnswers,
} from "../_constants/welcome-values.ts"

export const welcomePayloadSchema = z
	.object({
		name: z.string().trim().min(1),
		stage: z.enum(STAGE),
		areaId: z
			.number()
			.int()
			.min(0)
			.max(AREA_COUNT - 1)
			.nullable(),
		fnbType: z.enum(FNB_TYPE),
		customers: z.array(z.enum(CUSTOMER)).max(Object.keys(CUSTOMER).length),
		priceRange: z.enum(PRICE_RANGE),
	})
	.refine((payload) => (payload.stage === STAGE.fresh) === (payload.areaId === null), {
		path: ["areaId"],
	})

export type PayloadResult = { ok: true; payload: BusinessPayload } | { ok: false; field: string }

export function buildPayload(name: string | undefined, answers: WelcomeAnswers): PayloadResult {
	const parsed = welcomePayloadSchema.safeParse({
		name: name ?? "",
		stage: answers.stage,
		areaId: answers.stage === STAGE.fresh ? null : answers.areaId,
		fnbType: answers.fnbType,
		customers: [...new Set(answers.customers)],
		priceRange: answers.priceRange,
	})
	if (parsed.success) return { ok: true, payload: parsed.data }
	return { ok: false, field: String(parsed.error.issues[0]?.path[0] ?? "name") }
}
