import type { components } from "./schema.d.ts"

type Schemas = components["schemas"]

export type SessionData = Schemas["CurrentUserResponse"]
export type SessionUser = Schemas["UserResponse"]
export type BusinessProfile = Schemas["BusinessResponse"]
export type LoginPayload = Schemas["LoginRequest"]
export type RegisterPayload = Schemas["RegisterRequest"]
export type BusinessPayload = Schemas["UpdateBusinessRequest"]
export type ForgotPasswordPayload = Schemas["ForgotPasswordRequest"]
export type ResetPasswordPayload = Schemas["ResetPasswordRequest"]
export type DeleteBusinessPayload = Schemas["DeleteBusinessRequest"]
