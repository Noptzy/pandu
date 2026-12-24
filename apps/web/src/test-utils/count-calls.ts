import { http } from "msw"
import { apiServer } from "./api-server.ts"

export function countCalls(path: string, respond: () => Response) {
	const calls: URL[] = []
	apiServer.use(
		http.get(path, ({ request }) => {
			calls.push(new URL(request.url))
			return respond()
		}),
	)
	return calls
}
