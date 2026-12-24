import type { ReactElement } from "react"
import type { AnswerParagraph } from "./answer-text.ts"

export function AnswerParagraphs(props: { paragraphs: readonly AnswerParagraph[] }): ReactElement {
	return (
		<div className="grid gap-2.5 [overflow-wrap:anywhere]">
			{props.paragraphs.map((paragraph) => (
				<p key={paragraph.id}>
					{paragraph.segments.map((segment) => (
						<span key={segment.id} className={(segment.strong && "font-semibold") || undefined}>
							{segment.text}
						</span>
					))}
				</p>
			))}
		</div>
	)
}
