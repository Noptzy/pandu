import { ButtonLink, Dialog, Icon } from "@web/components/ui"
import type { ReactElement } from "react"
import { useAccountPrompt } from "../_hooks/use-account-prompt.ts"

export function AccountPromptDialog(): ReactElement {
	const view = useAccountPrompt()

	return (
		<Dialog
			title={view.title}
			description={view.description}
			closeIcon={<Icon name="x" />}
			isOpen={view.isOpen}
			onOpenChange={view.setOpen}
			footer={
				<>
					<ButtonLink to="/masuk" onClick={view.close}>
						{view.loginLabel}
					</ButtonLink>
					<ButtonLink variant="primary" to="/daftar" onClick={view.close}>
						{view.registerLabel}
					</ButtonLink>
				</>
			}
		>
			<p className="text-[14px] text-text-muted">{view.body}</p>
		</Dialog>
	)
}
