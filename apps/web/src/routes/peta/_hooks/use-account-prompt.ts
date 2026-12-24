import { useSelector } from "@tanstack/react-store"
import { ACCOUNT_PROMPT_COPY, ACCOUNT_PROMPT_TITLES } from "../_constants/account-prompt-copy.ts"
import {
	accountPromptActions,
	accountPromptStore,
	selectPromptKind,
} from "../_stores/account-prompt-store.ts"

export function useAccountPrompt() {
	const kind = useSelector(accountPromptStore, selectPromptKind)

	return {
		isOpen: kind !== null,
		title: kind ? ACCOUNT_PROMPT_TITLES[kind] : "",
		description: ACCOUNT_PROMPT_COPY.description,
		body: ACCOUNT_PROMPT_COPY.body,
		loginLabel: ACCOUNT_PROMPT_COPY.login,
		registerLabel: ACCOUNT_PROMPT_COPY.register,
		close: accountPromptActions.close,
		setOpen: (open: boolean) => {
			if (!open) accountPromptActions.close()
		},
	}
}
