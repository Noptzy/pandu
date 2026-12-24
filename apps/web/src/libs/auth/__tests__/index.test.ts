import { describe, expect, it } from "vitest"
import * as barrel from "../index.ts"

describe("auth barrel", () => {
	it("exposes the session, guards, mutations and helpers and nothing more", () => {
		expect(Object.keys(barrel).sort()).toEqual(
			[
				"BUSINESS_DELETED_TOAST",
				"HOME_PATH",
				"LOGIN_PATH",
				"LOGOUT_FAILED_TOAST_TITLE",
				"SESSION_EXPIRED_TOAST",
				"TOO_MANY_ATTEMPTS",
				"WELCOME_PATH",
				"WELCOME_RETAKE_SEARCH",
				"WRONG_CREDENTIALS",
				"allowsSignedIn",
				"authFeedback",
				"authKeys",
				"businessQueryOptions",
				"createSessionExpiry",
				"dropOwnerData",
				"endSession",
				"isAuthKey",
				"isRetakeHref",
				"isSessionKey",
				"landingPath",
				"markOnboarded",
				"readSession",
				"redirectIfSignedIn",
				"requireSession",
				"safeRedirect",
				"sessionQueryOptions",
				"sessionUserId",
				"startSession",
				"useActivityPing",
				"useDeleteBusiness",
				"useForgotPassword",
				"useKeepDraft",
				"useLogin",
				"useLogout",
				"useRegister",
				"useRestoredDraft",
				"useResetPassword",
				"useSaveBusiness",
				"useSession",
				"validateWelcomeSearch",
			].sort(),
		)
	})

	it("exposes real functions and values", () => {
		for (const fn of [
			barrel.useSession,
			barrel.useLogin,
			barrel.useRegister,
			barrel.useLogout,
			barrel.useSaveBusiness,
			barrel.requireSession,
			barrel.redirectIfSignedIn,
			barrel.safeRedirect,
			barrel.landingPath,
		]) {
			expect(fn).toBeTypeOf("function")
		}
		expect(barrel.authKeys.session).toEqual(["auth", "session"])
	})
})
