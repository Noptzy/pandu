import { beforeEach, describe, expect, it } from "vitest"
import {
	ACCOUNT_PROMPT,
	accountPromptActions,
	accountPromptStore,
	selectPromptKind,
} from "../account-prompt-store.ts"

beforeEach(() => accountPromptActions.close())

describe("accountPromptStore", () => {
	it("mulai tertutup", () => {
		expect(selectPromptKind(accountPromptStore.get())).toBeNull()
	})

	it("membuka untuk simpan incaran lalu simpan perbandingan", () => {
		accountPromptActions.open(ACCOUNT_PROMPT.save)
		expect(accountPromptStore.get().kind).toBe("save")
		accountPromptActions.open(ACCOUNT_PROMPT.compare)
		expect(accountPromptStore.get().kind).toBe("compare")
	})

	it("menutup dan aman ditutup berulang", () => {
		accountPromptActions.open(ACCOUNT_PROMPT.save)
		accountPromptActions.close()
		accountPromptActions.close()
		expect(accountPromptStore.get().kind).toBeNull()
	})
})
