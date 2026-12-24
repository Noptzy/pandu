import { AREA_PROFILE, type AreaProfile } from "@web/libs/api"

export const PROFILE_COPY: Record<
	AreaProfile,
	{ name: string; title: string; competitor: string }
> = {
	[AREA_PROFILE.coffee]: { name: "kedai kopi", title: "Kedai kopi", competitor: "kafe" },
	[AREA_PROFILE.eatery]: {
		name: "warung makan",
		title: "Warung makan",
		competitor: "restoran dan warung makan",
	},
}
