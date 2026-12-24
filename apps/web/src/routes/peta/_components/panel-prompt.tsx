import { Button, Icon } from "@web/components/ui"
import type { ReactElement } from "react"
import type { PanelPromptView } from "../_data/side-panel-view.ts"

type PanelPromptProps = {
	prompt: PanelPromptView
}

export function PanelPrompt(props: PanelPromptProps): ReactElement {
	const prompt = props.prompt

	return (
		<div className="flex items-start gap-3 p-4">
			<Icon name="map" size={20} className="mt-0.5 text-accent" />
			<div className="grid min-w-0 justify-items-start gap-2 [overflow-wrap:anywhere]">
				<div>
					<p className="text-[14px] font-semibold">{prompt.title}</p>
					<p className="mt-0.5 text-[13px] text-text-muted">{prompt.hint}</p>
				</div>
				{prompt.onAction && (
					<Button size="sm" onPress={prompt.onAction}>
						{prompt.actionLabel}
					</Button>
				)}
			</div>
		</div>
	)
}
