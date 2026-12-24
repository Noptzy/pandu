import { RECOVERY_ART, ScoreArt, SplitLayout } from "@web/components/features/auth"
import type { ReactElement, ReactNode } from "react"

export function RecoveryLayout(props: { children: ReactNode }): ReactElement {
	return (
		<SplitLayout brandLinked aside={<ScoreArt copy={RECOVERY_ART} />}>
			{props.children}
		</SplitLayout>
	)
}
