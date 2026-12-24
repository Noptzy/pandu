import { AreaMap } from "@web/components/features/map"
import { Button, NearView, SectionBoundary, Spinner } from "@web/components/ui"
import type { ReactElement } from "react"
import { ANSWER_MAP_COPY } from "./assistant-copy.ts"
import { type AnswerMapInput, useAnswerMap } from "./use-answer-map.ts"
import { useMapCaption } from "./use-map-caption.ts"

type AnswerMapProps = AnswerMapInput & { onOpen: () => void }

function MapField(props: AnswerMapInput): ReactElement {
	const map = useAnswerMap(props)
	return <AreaMap {...map} />
}

function MapPending(): ReactElement {
	return (
		<div role="status" className="grid h-full place-items-center text-[13px] text-text-muted">
			<span className="flex items-center gap-2">
				<Spinner />
				{ANSWER_MAP_COPY.loading}
			</span>
		</div>
	)
}

export function AnswerMap(props: AnswerMapProps): ReactElement {
	const caption = useMapCaption(props.mode, props.pickedArea)
	return (
		<figure className="m-0 min-w-0 overflow-hidden rounded-lg border border-border-strong bg-surface">
			<NearView className="relative h-[300px] bg-surface-2 max-[860px]:h-60 [&_.maplibregl-canvas-container]:touch-pan-y">
				<SectionBoundary
					name="answer-map"
					failedText={ANSWER_MAP_COPY.failed}
					pending={<MapPending />}
				>
					<MapField
						mode={props.mode}
						areaIds={props.areaIds}
						pickedArea={props.pickedArea}
						onPick={props.onPick}
					/>
				</SectionBoundary>
			</NearView>
			<figcaption className="flex items-center justify-between gap-3 border-t border-border py-2.5 pr-2.5 pl-4 text-[13px] leading-[18px] text-text-muted">
				<span aria-live="polite">
					{caption.name && <b className="font-semibold text-text">{caption.name}</b>}
					{caption.text}
				</span>
				<Button size="sm" icon="map" onPress={props.onOpen} className="flex-none">
					{ANSWER_MAP_COPY.open}
				</Button>
			</figcaption>
		</figure>
	)
}
