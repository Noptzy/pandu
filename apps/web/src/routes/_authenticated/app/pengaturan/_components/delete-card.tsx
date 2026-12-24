import { Button } from "@web/components/ui"
import type { ReactElement } from "react"
import { DELETE_COPY } from "../_constants/settings-copy.ts"
import { useDeleteDialog } from "../_hooks/use-delete-dialog.ts"
import { SettingsSection } from "./settings-section.tsx"

export function DeleteCard(): ReactElement {
	const view = useDeleteDialog()
	return (
		<SettingsSection title={DELETE_COPY.title} description={DELETE_COPY.description}>
			<Button onPress={view.open} className="text-danger">
				{DELETE_COPY.action}
			</Button>
		</SettingsSection>
	)
}
