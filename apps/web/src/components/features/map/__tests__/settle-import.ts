import { act } from "@testing-library/react"
import { vi } from "vitest"

export async function settleImport(): Promise<void> {
	await act(async () => {
		await vi.dynamicImportSettled()
	})
}
