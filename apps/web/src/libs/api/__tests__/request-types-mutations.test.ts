import { describe, expectTypeOf, it } from "vitest"
import type { MutationArgs, MutationBody, MutationData, MutationPath } from "../request-types.ts"
import type { components } from "../schema.d.ts"

type Schemas = components["schemas"]

describe("MutationPath", () => {
	it("lists the POST, PUT, PATCH and DELETE endpoints", () => {
		expectTypeOf<MutationPath<"post">>().toEqualTypeOf<
			| "/approvals/{id}/approve"
			| "/approvals/{id}/reject"
			| "/assistant/messages"
			| "/auth/activity"
			| "/auth/forgot-password"
			| "/auth/login"
			| "/auth/logout"
			| "/auth/register"
			| "/auth/reset-password"
			| "/menu"
			| "/production/plan"
			| "/sales"
			| "/sales/duplicates/removal-request"
			| "/sales/import"
			| "/sales/import/preview"
			| "/watchlist"
		>()
		expectTypeOf<MutationPath<"put">>().toEqualTypeOf<"/business" | "/production/weights">()
		expectTypeOf<MutationPath<"patch">>().toEqualTypeOf<"/menu/{id}">()
		expectTypeOf<MutationPath<"delete">>().toEqualTypeOf<
			"/business" | "/menu/{id}" | "/sales/{id}" | "/watchlist/{id}"
		>()
	})
})

describe("MutationBody", () => {
	it("resolves the JSON request body from the schema", () => {
		expectTypeOf<MutationBody<"/auth/login", "post">>().toEqualTypeOf<Schemas["LoginRequest"]>()
		expectTypeOf<MutationBody<"/auth/register", "post">>().toEqualTypeOf<
			Schemas["RegisterRequest"]
		>()
		expectTypeOf<MutationBody<"/business", "put">>().toEqualTypeOf<
			Schemas["UpdateBusinessRequest"]
		>()
		expectTypeOf<MutationBody<"/business", "delete">>().toEqualTypeOf<
			Schemas["DeleteBusinessRequest"]
		>()
		expectTypeOf<MutationBody<"/auth/forgot-password", "post">>().toEqualTypeOf<
			Schemas["ForgotPasswordRequest"]
		>()
		expectTypeOf<MutationBody<"/auth/reset-password", "post">>().toEqualTypeOf<
			Schemas["ResetPasswordRequest"]
		>()
	})

	it("is never for an endpoint without a body", () => {
		expectTypeOf<MutationBody<"/auth/logout", "post">>().toEqualTypeOf<never>()
	})
})

describe("MutationData", () => {
	it("resolves the success body of 200 and 201 and null for 204", () => {
		expectTypeOf<MutationData<"/auth/login", "post">>().toEqualTypeOf<
			Schemas["CurrentUserEnvelope"]
		>()
		expectTypeOf<MutationData<"/auth/register", "post">>().toEqualTypeOf<
			Schemas["CurrentUserEnvelope"]
		>()
		expectTypeOf<MutationData<"/business", "put">>().toEqualTypeOf<Schemas["BusinessEnvelope"]>()
		expectTypeOf<MutationData<"/auth/logout", "post">>().toEqualTypeOf<null>()
		expectTypeOf<MutationData<"/watchlist", "post">>().toEqualTypeOf<Schemas["WatchlistEnvelope"]>()
		expectTypeOf<MutationData<"/watchlist/{id}", "delete">>().toEqualTypeOf<null>()
	})
})

describe("MutationArgs", () => {
	it("requires the body when the endpoint has one", () => {
		expectTypeOf<MutationArgs<"/auth/login", "post">>().toEqualTypeOf<
			[body: Schemas["LoginRequest"], options?: { signal?: AbortSignal; idempotencyKey?: string }]
		>()
	})

	it("allows no arguments when the endpoint has no body", () => {
		expectTypeOf<MutationArgs<"/auth/logout", "post">>().toEqualTypeOf<
			[body?: undefined, options?: { signal?: AbortSignal; idempotencyKey?: string }]
		>()
	})

	it("requires the path id when the address has one, with or without a body", () => {
		expectTypeOf<MutationArgs<"/watchlist/{id}", "delete">>().toEqualTypeOf<
			[
				body: undefined,
				options: {
					params: { path: { id: string } }
					signal?: AbortSignal
					idempotencyKey?: string
				},
			]
		>()
		expectTypeOf<MutationArgs<"/menu/{id}", "patch">>().toEqualTypeOf<
			[
				body: Schemas["UpdateMenuItemRequest"],
				options: {
					params: { path: { id: string } }
					signal?: AbortSignal
					idempotencyKey?: string
				},
			]
		>()
	})
})
