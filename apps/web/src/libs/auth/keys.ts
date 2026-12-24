const AUTH_ROOT = "auth"
const BUSINESS_ROOT = "business"
const SESSION_LEAF = "session"
const ACTIVITY_ROOT = "session-activity"

export const authKeys = {
	session: [AUTH_ROOT, SESSION_LEAF] as const,
	activity: [ACTIVITY_ROOT] as const,
	login: [AUTH_ROOT, "login"] as const,
	register: [AUTH_ROOT, "register"] as const,
	logout: [AUTH_ROOT, "logout"] as const,
	forgotPassword: [AUTH_ROOT, "forgot-password"] as const,
	resetPassword: [AUTH_ROOT, "reset-password"] as const,
	business: [BUSINESS_ROOT] as const,
	saveBusiness: [BUSINESS_ROOT, "save"] as const,
	deleteBusiness: [BUSINESS_ROOT, "delete"] as const,
}

export function isAuthKey(key: readonly unknown[] | undefined): boolean {
	return key?.[0] === AUTH_ROOT
}

export function isSessionKey(key: readonly unknown[] | undefined): boolean {
	return key?.[0] === AUTH_ROOT && key[1] === SESSION_LEAF
}
