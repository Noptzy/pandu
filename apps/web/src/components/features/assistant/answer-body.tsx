import { ApprovalCard } from "@web/components/features/approval"
import { CopyButton, IconButton, SectionBoundary } from "@web/components/ui"
import type { ReactElement } from "react"
import { AnswerMap } from "./answer-map.tsx"
import { AnswerParagraphs } from "./answer-paragraphs.tsx"
import { AreaTable, AreaTableSkeleton } from "./area-table.tsx"
import { ASSISTANT_COPY } from "./assistant-copy.ts"
import type { Turn } from "./assistant-turns.ts"
import type { ChatSettings } from "./chat-context.ts"
import { GuestInvite } from "./guest-invite.tsx"
import { GuestSave } from "./guest-save.tsx"
import { ProductionTable } from "./production-table.tsx"
import { useTurn } from "./use-turn.ts"
import { WorkLine } from "./work-line.tsx"

type AnswerBodyProps = { turn: Turn; settings: ChatSettings }

export function AnswerBody(props: AnswerBodyProps): ReactElement {
	const view = useTurn(props.turn, props.settings)
	return (
		<>
			{view.work && <WorkLine work={view.work} onToggle={view.toggleWork} />}
			{view.paragraphs.length > 0 && <AnswerParagraphs paragraphs={view.paragraphs} />}
			{view.map && (
				<AnswerMap
					mode={view.mode}
					areaIds={view.areaIds}
					pickedArea={props.turn.pickedArea}
					onPick={view.pick}
					onOpen={view.openMap}
				/>
			)}
			{view.hasTable && (
				<SectionBoundary
					name="area-table"
					failedText={ASSISTANT_COPY.tableFailed}
					pending={<AreaTableSkeleton />}
				>
					<AreaTable ids={view.areaIds} mode={view.mode} hasLetters={view.hasLetters} />
					{view.offersSave && <GuestSave turn={props.turn} />}
				</SectionBoundary>
			)}
			{view.production.length > 0 && <ProductionTable rows={view.production} />}
			{view.approvals.map((approval) => (
				<ApprovalCard key={approval.id} approval={approval} onDecided={view.decide} />
			))}
			{view.signIn && <GuestInvite title={view.signIn.title} text={view.signIn.description} />}
			{view.hasTools && (
				<div className="-mt-1.5 -ml-2 flex gap-0.5">
					<CopyButton text={view.plainText} label={ASSISTANT_COPY.copy} className="size-8" />
					{view.showsMapLink && (
						<IconButton
							icon="map"
							tip={ASSISTANT_COPY.showOnMap}
							aria-label={ASSISTANT_COPY.showOnMap}
							onPress={view.openMap}
							className="size-8"
						/>
					)}
				</div>
			)}
		</>
	)
}
