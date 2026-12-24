import { z } from "zod"
import { PETA_MODES } from "../_constants/modes.ts"

export const petaSearchSchema = z.object({
	mode: z.enum(PETA_MODES).optional().catch(undefined),
	area: z.number().int().nonnegative().optional().catch(undefined),
	tanya: z.string().optional().catch(undefined),
})

export type PetaSearch = z.infer<typeof petaSearchSchema>
