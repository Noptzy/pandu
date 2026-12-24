export type AnswerSegment = {
	readonly id: string
	readonly text: string
	readonly strong: boolean
}

export type AnswerParagraph = {
	readonly id: string
	readonly segments: readonly AnswerSegment[]
}

const STRONG = /\*\*(.+?)\*\*/g
const WORDS = /\s*\S+\s*/g

function linesOf(text: string): readonly string[] {
	return text
		.split(/\n+/)
		.map((line) => line.trim())
		.filter(Boolean)
}

function wordsOf(text: string): readonly string[] {
	return text.match(WORDS) ?? []
}

export function plainAnswer(text: string): string {
	return linesOf(text).join("\n\n").replaceAll(STRONG, "$1")
}

export function countWords(text: string): number {
	return linesOf(text)
		.flatMap((line) => line.split(STRONG))
		.reduce((total, part) => total + wordsOf(part).length, 0)
}

export function toParagraphs(text: string, shownWords: number | null): readonly AnswerParagraph[] {
	let left = shownWords ?? Number.POSITIVE_INFINITY
	return linesOf(text)
		.map((line, row) => ({
			id: `p${row}`,
			segments: line.split(STRONG).flatMap((part, column) => {
				const words = wordsOf(part).slice(0, Math.max(0, left))
				left -= words.length
				const segment = { id: `s${column}`, text: words.join(""), strong: column % 2 === 1 }
				return segment.text ? [segment] : []
			}),
		}))
		.filter((paragraph) => paragraph.segments.length > 0)
}
