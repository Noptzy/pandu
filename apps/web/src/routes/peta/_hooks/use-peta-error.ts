import type { ErrorComponentProps } from "@tanstack/react-router"
import { toSupportCode } from "@web/components/features/area"
import { toUserMessage } from "@web/libs/api"
import { useRetry } from "@web/routes/_hooks"
import { PETA_COPY } from "../_constants/peta-copy.ts"

export function usePetaError(props: ErrorComponentProps) {
	return {
		title: PETA_COPY.errorTitle,
		message: toUserMessage(props.error),
		supportCode: toSupportCode(props.error, PETA_COPY.supportCode),
		retry: useRetry(props.reset),
	}
}
