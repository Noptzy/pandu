import { screen } from "@testing-library/react"
import { ONBOARDED_SESSION } from "./auth-fixtures.ts"
import { mockSession } from "./auth-server.ts"
import { renderAt } from "./render-app.tsx"

export const OPEN_APP_TIMEOUT_MS = 15000

export async function openApp(path = "/app/chat") {
	mockSession(ONBOARDED_SESSION)
	const router = renderAt(path)
	await screen.findByRole(
		"navigation",
		{ name: "Menu dashboard" },
		{ timeout: OPEN_APP_TIMEOUT_MS },
	)
	const queryClient = router.options.context.queryClient
	queryClient.setQueryData(["menu", "private"], [1, 2, 3])
	return { router, queryClient }
}
