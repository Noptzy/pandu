import { type MethodProfile, PROFILE_LABELS } from "@web/components/features/area"

const LIST = new Intl.ListFormat("id-ID", { type: "conjunction" })

export function compareQuestion(names: readonly string[], profile: MethodProfile): string {
	return `Bandingkan ${LIST.format(names)} untuk ${PROFILE_LABELS[profile]}. Mana yang paling cocok dan kenapa?`
}
