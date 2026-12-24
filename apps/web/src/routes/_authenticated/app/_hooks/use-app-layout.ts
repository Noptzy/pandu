import { useNavigate } from "@tanstack/react-router"
import type { AppShellProps } from "@web/components/layout"
import { LOGIN_PATH, useLogout, useSession } from "@web/libs/auth"
import { useApprovalCount } from "./use-approval-count.ts"
import { useBusinessArea } from "./use-business-area.ts"

type AppLayoutProps = Omit<AppShellProps, "children">

export function useAppLayout(): AppLayoutProps {
	const session = useSession()
	const logout = useLogout()
	const navigate = useNavigate()
	const pendingApprovals = useApprovalCount()
	const { area } = useBusinessArea()

	const onLogout = async () => {
		if (logout.isPending) return
		const signedOut = await logout.mutateAsync().then(
			() => true,
			() => false,
		)
		if (signedOut) await navigate({ to: LOGIN_PATH })
	}

	return {
		businessName: session.data?.business.name ?? null,
		district: area?.name ?? null,
		pendingApprovals,
		onLogout,
		isLoggingOut: logout.isPending,
	}
}
