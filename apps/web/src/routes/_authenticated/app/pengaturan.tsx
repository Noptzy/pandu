import { createFileRoute } from "@tanstack/react-router"
import { Page, PageHead } from "@web/components/layout"
import type { ReactElement } from "react"
import { AccountCard } from "./pengaturan/_components/account-card.tsx"
import { DeleteCard } from "./pengaturan/_components/delete-card.tsx"
import { DeleteDialog } from "./pengaturan/_components/delete-dialog.tsx"
import { ProfileCard } from "./pengaturan/_components/profile-card.tsx"
import { PAGE_COPY } from "./pengaturan/_constants/settings-copy.ts"
import { closeDeleteDialog } from "./pengaturan/_stores/delete-dialog-store.ts"

export const Route = createFileRoute("/_authenticated/app/pengaturan")({
	onLeave: closeDeleteDialog,
	component: SettingsPage,
})

function SettingsPage(): ReactElement {
	return (
		<Page>
			<PageHead title={PAGE_COPY.title} />
			<div className="border-t border-border">
				<ProfileCard />
				<AccountCard />
				<DeleteCard />
			</div>
			<DeleteDialog />
		</Page>
	)
}
