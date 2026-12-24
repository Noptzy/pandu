import { goToAccount } from "../_stores/register-store.ts"
import { focusFieldSoon } from "./focus-field-soon.ts"

export function backToAccount(): void {
	goToAccount()
	focusFieldSoon("name")
}
