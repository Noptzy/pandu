import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import type { SessionData } from "@web/libs/api"
import type { ReactNode } from "react"
import { FRESH_SESSION } from "./auth-fixtures.ts"
import { mockSession } from "./auth-server.ts"
import { createTestQueryClient } from "./query-wrapper.tsx"
import { renderInRouter } from "./render-app.tsx"
import { mockThirtyAreas } from "./sambutan-fixtures.ts"

type PartOptions = { session?: SessionData; setup?: () => void }

export async function renderPart(node: ReactNode, marker: string, options: PartOptions = {}) {
	mockSession(options.session ?? FRESH_SESSION)
	mockThirtyAreas()
	options.setup?.()
	const queryClient = createTestQueryClient()
	const router = renderInRouter(node, queryClient)
	await screen.findByText(marker, undefined, { timeout: 10_000 })
	return { router, queryClient, user: userEvent.setup() }
}
