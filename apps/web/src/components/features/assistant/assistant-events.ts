import type { Approval } from "@web/libs/api"
import { z } from "zod"

const MAP_MODES = { kopi: "kopi", makan: "makan", kepadatan: "sebaran" } as const

const areaId = z.number().int().nonnegative()

export const mapEffect = z
	.object({
		mode: z.enum(["kopi", "makan", "kepadatan"]).nullish(),
		select: areaId.nullish(),
		compare: z.array(areaId).nullish(),
	})
	.transform((effect) => ({
		mode: effect.mode ? MAP_MODES[effect.mode] : null,
		select: effect.select ?? null,
		compare: effect.compare ?? [],
	}))

function toPendingApproval(data: {
	approvalId: string
	kind: Approval["kind"]
	title: string
	description: string
	details: Approval["details"]
}): Approval {
	const { approvalId, ...rest } = data
	return { ...rest, id: approvalId, status: "pending", requestedAt: new Date().toISOString() }
}

const events = {
	conversation: z
		.object({ conversationId: z.string().min(1) })
		.transform((data) => ({ type: "conversation" as const, ...data })),
	plan: z
		.object({ steps: z.array(z.object({ id: z.string(), title: z.string() })) })
		.transform((data) => ({ type: "plan" as const, ...data })),
	step: z
		.object({
			id: z.string(),
			status: z.enum(["running", "done", "failed"]),
			detail: z.string(),
			map: mapEffect.nullish(),
		})
		.transform((data) => ({ ...data, type: "step" as const, map: data.map ?? null })),
	production: z
		.object({
			rows: z.array(
				z.object({
					name: z.string(),
					unit: z.string(),
					stock: z.number(),
					dailySales: z.number(),
					quantity: z.number(),
				}),
			),
		})
		.transform((data) => ({ type: "production" as const, ...data })),
	approval: z
		.object({
			approvalId: z.string().min(1),
			kind: z.enum(["save_watchlist", "save_production_plan", "delete_duplicate_sales"]),
			title: z.string(),
			description: z.string(),
			details: z.array(z.object({ label: z.string(), value: z.string() })),
		})
		.transform((data) => ({ type: "approval" as const, approval: toPendingApproval(data) })),
	signin: z
		.object({ title: z.string(), description: z.string() })
		.transform((data) => ({ type: "signin" as const, ...data })),
	answer: z
		.object({ text: z.string(), mode: z.enum(["model", "local"]) })
		.transform((data) => ({ type: "answer" as const, ...data })),
	error: z.object({ message: z.string() }).transform(() => ({ type: "error" as const })),
}

export type AssistantEvent = z.output<(typeof events)[keyof typeof events]>

export type AssistantMapEffect = z.output<typeof mapEffect>

function isEventName(name: string): name is keyof typeof events {
	return Object.hasOwn(events, name)
}

export function parseAssistantEvent(name: string, data: unknown): AssistantEvent | null {
	return isEventName(name) ? events[name].parse(data) : null
}
