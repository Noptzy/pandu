import { TextLink } from "@web/components/ui"
import type { ReactElement } from "react"
import { BACK_TO_LOGIN } from "../_constants/auth-copy.ts"
import { SwitchLine } from "./switch-line.tsx"

export function BackToLogin(): ReactElement {
	return (
		<SwitchLine>
			<TextLink to="/masuk">{BACK_TO_LOGIN}</TextLink>
		</SwitchLine>
	)
}
