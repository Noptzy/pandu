import { AREA_CARD_COPY } from "./area-card-copy.ts"

const DOUBLED_LEAD = /^([^:(]+): \1 ?/

export type NoteItem = {
	readonly id: string
	readonly text: string
}

export function cleanNote(note: string): string {
	return note.trim().replace(DOUBLED_LEAD, "$1 ")
}

export function cleanNotes(notes: readonly string[], prefix: string): readonly NoteItem[] {
	return notes
		.map(cleanNote)
		.filter((text) => text.length > 0)
		.map((text, index) => ({ id: `${prefix}-${index}`, text }))
}

export function confidenceNote(confidence: string): string | null {
	const level = confidence.trim().toLowerCase()
	return level ? `${AREA_CARD_COPY.confidence} ${level}` : null
}
