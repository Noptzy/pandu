import { AreaShapes } from "@web/components/features/area-shapes"
import type { ReactElement } from "react"
import { ART_LABEL, ART_MAP_LABEL, type ArtCopy } from "./art-copy.ts"
import { ArtPanel } from "./art-panel.tsx"
import { ART_TOP_COUNT, useScoreArt } from "./use-score-art.ts"

export function ScoreArt(props: { copy: ArtCopy }): ReactElement {
	const view = useScoreArt()
	return (
		<ArtPanel label={ART_LABEL} title={props.copy.title} text={props.copy.text} top={view.top}>
			<AreaShapes label={ART_MAP_LABEL} mode="kopi" ranks={ART_TOP_COUNT} />
		</ArtPanel>
	)
}
