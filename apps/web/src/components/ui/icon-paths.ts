export type IconShape = {
	readonly tag: "path" | "circle" | "rect"
	readonly attrs: Readonly<Record<string, string | number>>
}

const path = (d: string): IconShape => ({ tag: "path", attrs: { d } })
const circle = (cx: number, cy: number, r: number): IconShape => ({
	tag: "circle",
	attrs: { cx, cy, r },
})
const rect = (x: number, y: number, width: number, height: number, rx: number): IconShape => ({
	tag: "rect",
	attrs: { x, y, width, height, rx },
})

export const shapeKey = (shape: IconShape): string =>
	`${shape.tag}:${Object.values(shape.attrs).join(",")}`

export const iconShapes = {
	alert: [circle(12, 12, 9), path("M12 8v5M12 16h.01")],
	arrow: [path("M5 12h14M13 6l6 6-6 6")],
	"arrow-up-right": [path("M7 17 17 7M9 7h8v8")],
	bell: [path("M6 8a6 6 0 1 1 12 0c0 7 3 9 3 9H3s3-2 3-9"), path("M10.3 21a1.9 1.9 0 0 0 3.4 0")],
	bookmark: [path("M6 3h12v18l-6-4-6 4V3Z")],
	bowl: [path("M3 12h18a9 9 0 0 1-18 0ZM7 8c0-2 2-2 2-4M12 8c0-2 2-2 2-4")],
	bread: [path("M5 11a4 4 0 0 1 3-6h8a4 4 0 0 1 3 6v8H5v-8Z")],
	burger: [path("M4 6h16M4 12h16M4 18h16")],
	cal: [rect(4, 5, 16, 15, 2), path("M4 10h16M9 3v4M15 3v4")],
	calc: [
		rect(5, 3, 14, 18, 2),
		path("M8 7h8M8 12h.01M12 12h.01M16 12h.01M8 16h.01M12 16h.01M16 16h.01"),
	],
	chart: [path("M4 20V10M10 20V4M16 20v-7M22 20H2")],
	chat: [path("M21 12a8 8 0 0 1-11.6 7.1L4 20l1-4.6A8 8 0 1 1 21 12Z")],
	check: [path("m5 12 5 5 9-10")],
	clip: [path("m20 12-8.5 8.5a5 5 0 0 1-7-7L13 5a3.5 3.5 0 0 1 5 5l-8.5 8.5a2 2 0 0 1-3-3L14 8")],
	clock: [circle(12, 12, 9), path("M12 7v5l3 2")],
	coffee: [
		path("M4 8h13v5a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5V8ZM17 10h1.5a2.5 2.5 0 0 1 0 5H17M8 3v2M12 3v2"),
	],
	cols: [rect(3, 4, 18, 16, 2), path("M9 4v16M15 4v16")],
	copy: [rect(9, 9, 11, 11, 2), path("M15 9V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h3")],
	cookie: [circle(12, 12, 8), path("M9 10h.01M14 9h.01M15 14h.01M10 15h.01")],
	cup: [
		path("M5 8h12v6a5 5 0 0 1-5 5h-2a5 5 0 0 1-5-5V8ZM17 10h1.5a2.5 2.5 0 0 1 0 5H17M8 2v3M12 2v3"),
	],
	delivery: [
		path(
			"M3 7h13v10H3zM16 10h3l2 3v4h-5M7 20a2 2 0 1 0 0-4 2 2 0 0 0 0 4ZM17 20a2 2 0 1 0 0-4 2 2 0 0 0 0 4Z",
		),
	],
	down: [path("m6 9 6 6 6-6")],
	drink: [path("M6 7h12l-1.5 13h-9L6 7ZM5 7h14M12 7l2-4")],
	download: [path("M12 3v12M7 10l5 5 5-5"), path("M4 15v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4")],
	edit: [path("M4 20h4L19 9l-4-4L4 16v4Z")],
	eye: [path("M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12Z"), circle(12, 12, 3)],
	"eye-off": [
		path(
			"M3 3l18 18M10.6 5.1A10 10 0 0 1 12 5c6.4 0 10 7 10 7a17 17 0 0 1-3 3.9M6.6 6.6A17 17 0 0 0 2 12s3.6 7 10 7c1.6 0 3-.4 4.3-1",
		),
		path("M9.9 9.9a3 3 0 0 0 4.2 4.2"),
	],
	file: [path("M14 3H6v18h12V7l-4-4Z"), path("M14 3v4h4M9 13h6M9 17h6")],
	filter: [path("M4 5h16l-6 8v6l-4-2v-4L4 5Z")],
	gear: [
		circle(12, 12, 3),
		path(
			"M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1Z",
		),
	],
	grid: [rect(4, 4, 7, 7, 2), rect(13, 4, 7, 7, 2), rect(4, 13, 7, 7, 2), rect(13, 13, 7, 7, 2)],
	help: [circle(12, 12, 9), path("M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.6.3-1 .9-1 1.6v.6M12 17h.01")],
	home: [path("M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1v-9.5Z")],
	info: [circle(12, 12, 9), path("M12 11v5M12 8h.01")],
	layers: [path("m12 3 9 5-9 5-9-5 9-5Z"), path("m3 13 9 5 9-5")],
	left: [path("m15 6-6 6 6 6")],
	lock: [rect(5, 11, 14, 10, 2), path("M8 11V8a4 4 0 0 1 8 0v3")],
	logout: [path("M15 4h3a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2h-3M10 16l-4-4 4-4M6 12h10")],
	map: [path("M9 4 3 6v14l6-2 6 2 6-2V4l-6 2-6-2Z"), path("M9 4v14M15 6v14")],
	menu: [path("M4 7h16M4 12h16M4 17h16")],
	moon: [path("M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5Z")],
	ok: [circle(12, 12, 9), path("m8 12 3 3 5-6")],
	panel: [rect(3, 3, 18, 18, 2), path("M9 3v18")],
	play: [path("M8 5.5v13l11-6.5-11-6.5Z")],
	plus: [path("M12 5v14M5 12h14")],
	pot: [
		path("M4 10h16v5a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5v-5Z"),
		path("M2 10h20M9 6.5c0-1 1-1.5 1-2.5M14 6.5c0-1 1-1.5 1-2.5"),
	],
	refresh: [path("M20 11a8 8 0 1 0-2.3 5.7M20 4v7h-7")],
	right: [path("m9 6 6 6-6 6")],
	scale: [path("M12 3v18M5 7h14M7 7l-3 7a3 3 0 0 0 6 0L7 7ZM17 7l-3 7a3 3 0 0 0 6 0l-3-7Z")],
	search: [circle(11, 11, 7), path("m20 20-3.5-3.5")],
	"search-map": [circle(11, 11, 7), path("m20 20-3.5-3.5M8 11h6M11 8v6")],
	send: [path("M12 19V5M6 11l6-6 6 6")],
	"send-right": [path("M5 12h14M13 6l6 6-6 6")],
	sliders: [
		path("M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12"),
		circle(16, 6, 2),
		circle(10, 12, 2),
		circle(18, 18, 2),
	],
	sort: [path("m7 15 5 5 5-5M7 9l5-5 5 5")],
	spark: [
		path("M12 3v4M12 17v4M3 12h4M17 12h4M6 6l2.5 2.5M15.5 15.5 18 18M6 18l2.5-2.5M15.5 8.5 18 6"),
	],
	store: [
		path("M4 10v10h16V10M3 10l2-6h14l2 6a3 3 0 0 1-6 0 3 3 0 0 1-6 0 3 3 0 0 1-6 0ZM10 20v-5h4v5"),
	],
	sun: [
		circle(12, 12, 4),
		path(
			"M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4",
		),
	],
	trash: [path("M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3")],
	upload: [path("M12 15V3M7 8l5-5 5 5"), path("M4 15v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4")],
	x: [path("M6 6l12 12M18 6 6 18")],
} as const satisfies Record<string, readonly IconShape[]>

export type IconName = keyof typeof iconShapes
