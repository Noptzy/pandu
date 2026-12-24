import { ButtonLink, ReviewList } from "@web/components/ui"
import type { BusinessProfile } from "@web/libs/api"
import type { ReactElement } from "react"
import { PROFILE_CARD_COPY } from "../_constants/settings-copy.ts"
import { useProfileAnswers } from "../_hooks/use-profile-answers.ts"

export function ProfileAnswers(props: { business: BusinessProfile }): ReactElement {
	const view = useProfileAnswers(props.business)
	return (
		<>
			<ReviewList rows={view.rows} className="w-full max-w-[640px]" />
			<ButtonLink to="/sambutan" search={view.retakeSearch} onClick={view.restartWelcome}>
				{PROFILE_CARD_COPY.retake}
			</ButtonLink>
		</>
	)
}
