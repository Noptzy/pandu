import { Button, Spinner } from "@web/components/ui"
import type { ReactElement } from "react"
import { NAME_COPY, PROFILE_CARD_COPY } from "../_constants/settings-copy.ts"
import { useProfileCard } from "../_hooks/use-profile-card.ts"
import { ProfileAnswers } from "./profile-answers.tsx"
import { ProfileForm } from "./profile-form.tsx"
import { SettingsSection } from "./settings-section.tsx"

export function ProfileCard(): ReactElement {
	const view = useProfileCard()
	return (
		<>
			{view.isLoading && (
				<p
					role="status"
					className="flex items-center gap-3 border-b border-border py-7 text-text-muted"
				>
					<Spinner />
					{PROFILE_CARD_COPY.loading}
				</p>
			)}
			{view.isFailed && (
				<div role="alert" className="grid justify-items-start gap-3 border-b border-border py-7">
					<p>{PROFILE_CARD_COPY.failed}</p>
					<Button isPending={view.isRetrying} onPress={view.retry}>
						{PROFILE_CARD_COPY.retry}
					</Button>
				</div>
			)}
			{view.business && (
				<>
					<SettingsSection title={NAME_COPY.title} description={NAME_COPY.description}>
						<ProfileForm business={view.business} />
					</SettingsSection>
					<SettingsSection
						title={PROFILE_CARD_COPY.title}
						description={PROFILE_CARD_COPY.description}
					>
						<ProfileAnswers business={view.business} />
					</SettingsSection>
				</>
			)}
		</>
	)
}
