import type { QueryClient } from "@tanstack/react-query"
import { loadExampleTurn } from "./example-turn.ts"
import { landingActions } from "./landing-store.ts"

export async function openExample(client: QueryClient): Promise<void> {
	const [{ assistantActions }, turn] = await Promise.all([
		import("@web/components/features/assistant"),
		loadExampleTurn(client)
			.catch(() => loadExampleTurn(client))
			.catch(() => null),
	])
	if (turn) assistantActions.showExample(turn)
}

export function leaveLanding(): void {
	landingActions.reset()
	void import("@web/components/features/assistant").then(({ assistantActions }) =>
		assistantActions.hideExample(),
	)
}
