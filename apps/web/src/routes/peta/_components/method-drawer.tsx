import type { MethodProfile } from "@web/components/features/area"
import { Sheet } from "@web/components/ui"
import type { ReactElement } from "react"
import { useMethodDrawer } from "../_hooks/use-method-drawer.ts"
import { Faq } from "./faq.tsx"
import { MethodAssistant } from "./method-assistant.tsx"
import { MethodFacts } from "./method-facts.tsx"
import { MethodWeights } from "./method-weights.tsx"

export type MethodDrawerProps = {
	open: boolean
	onOpenChange: (open: boolean) => void
	profile: MethodProfile
}

export function MethodDrawer(props: MethodDrawerProps): ReactElement {
	const view = useMethodDrawer(props.profile)

	return (
		<Sheet
			title={view.title}
			isOpen={props.open}
			onOpenChange={props.onOpenChange}
			footer={<p className="m-0">{view.attribution}</p>}
		>
			<p className="m-0 text-[15px] leading-[23px] text-text-muted">{view.lead}</p>
			<MethodWeights view={view} />
			<MethodAssistant view={view} />
			<MethodFacts view={view} />
			<Faq items={view.faq} />
		</Sheet>
	)
}
