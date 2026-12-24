import { z } from "zod"

export const chatSearchSchema = z.object({
	tanya: z.string().optional().catch(undefined),
})
