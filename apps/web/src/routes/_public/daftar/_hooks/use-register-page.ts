import { getRouteApi } from "@tanstack/react-router"
import { useSelector } from "@tanstack/react-store"
import { waitText } from "@web/libs/api"
import { useCooldown } from "@web/libs/cooldown"
import { STEP_STATUS, SUBMIT_LABEL } from "../_constants/register-copy.ts"
import { backToAccount } from "../_data/register-navigation.ts"
import { registerCooldown } from "../_stores/register-cooldown.ts"
import { REGISTER_STEP, registerStore } from "../_stores/register-store.ts"

const route = getRouteApi("/_public/daftar")

export function useRegisterPage() {
	const step = useSelector(registerStore, (state) => state.step)
	const wentBack = useSelector(registerStore, (state) => state.wentBack)
	const redirect = route.useSearch({ select: (search) => search.redirect })
	const wait = useCooldown(registerCooldown)
	return {
		accountHidden: step !== REGISTER_STEP.account,
		businessHidden: step !== REGISTER_STEP.business,
		wentBack,
		status: STEP_STATUS[step],
		loginSearch: redirect ? { redirect } : {},
		isWaiting: wait.active,
		submitLabel: wait.active ? `Coba lagi dalam ${waitText(wait.remaining)}` : SUBMIT_LABEL,
		onBack: backToAccount,
	}
}
