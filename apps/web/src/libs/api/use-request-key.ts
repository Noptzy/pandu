import { useState } from "react"
import { createRequestKey, type RequestKey } from "./request-key.ts"

export function useRequestKey(): RequestKey {
	const [requestKey] = useState(createRequestKey)
	return requestKey
}
