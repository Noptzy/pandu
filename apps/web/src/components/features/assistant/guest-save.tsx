import { PermissionBox, PermissionResult } from "@web/components/features/approval"
import { Button } from "@web/components/ui"
import type { ReactElement } from "react"
import { GUEST_COPY } from "./assistant-copy.ts"
import type { Turn } from "./assistant-turns.ts"
import { GuestInvite } from "./guest-invite.tsx"
import { useGuestSave } from "./use-guest-save.ts"

export function GuestSave(props: { turn: Turn }): ReactElement {
	const view = useGuestSave(props.turn)
	return (
		<>
			{view.choice === "waiting" && (
				<PermissionBox label={GUEST_COPY.group} title={view.title} text={view.text}>
					<Button size="sm" onPress={view.skip}>
						{GUEST_COPY.skip}
					</Button>
					<Button size="sm" variant="primary" onPress={view.save}>
						{GUEST_COPY.save}
					</Button>
				</PermissionBox>
			)}
			{view.choice === "save" && (
				<GuestInvite title={GUEST_COPY.inviteTitle} text={GUEST_COPY.inviteText} />
			)}
			{view.choice === "skip" && (
				<PermissionResult isDone={false} lead="" rest={GUEST_COPY.skipped} />
			)}
		</>
	)
}
