import { ReviewList } from "@web/components/ui"
import type { ReactElement } from "react"
import { ACCOUNT_COPY } from "../_constants/settings-copy.ts"
import { useAccountCard } from "../_hooks/use-account-card.ts"
import { SettingsSection } from "./settings-section.tsx"

export function AccountCard(): ReactElement {
	const view = useAccountCard()
	return (
		<SettingsSection title={ACCOUNT_COPY.title} description={ACCOUNT_COPY.description}>
			<ReviewList rows={view.rows} className="w-full max-w-[640px]" />
		</SettingsSection>
	)
}
