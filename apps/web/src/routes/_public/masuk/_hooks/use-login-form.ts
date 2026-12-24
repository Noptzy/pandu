import { getRouteApi, useRouter } from "@tanstack/react-router"
import { applyServerFeedback, reportInvalidFields, useAppForm } from "@web/components/ui/form"
import { waitText } from "@web/libs/api"
import { authFeedback, landingPath, useLogin } from "@web/libs/auth"
import { useCooldown } from "@web/libs/cooldown"
import { LOGIN_FIELDS, toLoginFeedback } from "../_data/login-feedback.ts"
import { EMPTY_LOGIN, loginSchema, toLoginPayload } from "../_schema/login-schema.ts"
import { loginCooldown } from "../_stores/login-cooldown.ts"

const route = getRouteApi("/_public/masuk")

export function useLoginForm() {
	const redirect = route.useSearch({ select: (search) => search.redirect })
	const router = useRouter()
	const login = useLogin()
	const wait = useCooldown(loginCooldown)
	const form = useAppForm({
		defaultValues: EMPTY_LOGIN,
		validators: { onChange: loginSchema, onSubmit: loginSchema },
		onSubmitInvalid: ({ formApi }) => reportInvalidFields(formApi, LOGIN_FIELDS),
		onSubmit: async ({ value, formApi }) => {
			if (loginCooldown.store.get().remaining > 0) return
			const session = await login
				.mutateAsync(toLoginPayload(value))
				.catch((error: unknown) => {
					const retryAfter = authFeedback(error).retryAfter
					if (retryAfter !== null) loginCooldown.start(retryAfter)
					applyServerFeedback(formApi, toLoginFeedback(error), LOGIN_FIELDS)
					return null
				})
				.finally(() => login.reset())
			if (session) await router.navigate({ href: landingPath(session, redirect ?? null) })
		},
	})
	return {
		form,
		submitLabel: wait.active ? `Coba lagi dalam ${waitText(wait.remaining)}` : "Masuk",
		isWaiting: wait.active,
		registerSearch: redirect ? { redirect } : {},
	}
}
