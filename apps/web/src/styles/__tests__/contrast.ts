const CHANNELS = [1, 3, 5] as const
const BODY_TEXT_RATIO = 4.5

function linear(channel: number): number {
	const value = channel / 255
	return value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4
}

function luminance(hex: string): number {
	const [red = 0, green = 0, blue = 0] = CHANNELS.map((start) =>
		linear(Number.parseInt(hex.slice(start, start + 2), 16)),
	)
	return 0.2126 * red + 0.7152 * green + 0.0722 * blue
}

export function contrastRatio(foreground: string, background: string): number {
	const [lighter = 0, darker = 0] = [luminance(foreground), luminance(background)].sort(
		(a, b) => b - a,
	)
	return (lighter + 0.05) / (darker + 0.05)
}

export function tokenValue(block: string, name: string): string {
	const match = new RegExp(`${name}: (#[0-9a-fA-F]{6});`).exec(block)
	return match?.[1] ?? ""
}

export { BODY_TEXT_RATIO }
