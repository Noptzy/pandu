import { useSession } from "@web/libs/auth"
import { ACCOUNT_COPY } from "../_constants/settings-copy.ts"

export function useAccountCard() {
	const user = useSession().data?.user
	return {
		rows: [
			{ label: ACCOUNT_COPY.name, value: user?.name ?? "" },
			{ label: ACCOUNT_COPY.email, value: user?.email ?? "" },
		],
	}
}
