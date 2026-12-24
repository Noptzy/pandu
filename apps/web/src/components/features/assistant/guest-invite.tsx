import { Link } from "@tanstack/react-router"
import { PermissionBox } from "@web/components/features/approval"
import { buttonStyles } from "@web/components/ui"
import type { ReactElement } from "react"
import { GUEST_COPY } from "./assistant-copy.ts"

export function GuestInvite(props: { title: string; text: string }): ReactElement {
	return (
		<PermissionBox label={props.title} title={props.title} text={props.text}>
			<Link to="/masuk" className={buttonStyles({ size: "sm" })}>
				{GUEST_COPY.login}
			</Link>
			<Link to="/daftar" className={buttonStyles({ variant: "primary", size: "sm" })}>
				{GUEST_COPY.register}
			</Link>
		</PermissionBox>
	)
}
