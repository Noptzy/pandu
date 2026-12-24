import { AreaShapes } from "@web/components/features/area-shapes"
import { ArtPanel } from "@web/components/features/auth"
import type { ReactElement } from "react"
import { PREVIEW_COPY } from "../_constants/welcome-copy.ts"
import { useWelcomePreview } from "../_hooks/use-welcome-preview.ts"

export function WelcomePreview(): ReactElement {
	const view = useWelcomePreview()
	return (
		<ArtPanel label={PREVIEW_COPY.label} title={view.title} text={view.text} top={view.top}>
			<AreaShapes
				label={view.mapLabel}
				mode={view.mode}
				ranks={view.top.length}
				focusId={view.focusId}
			/>
		</ArtPanel>
	)
}
