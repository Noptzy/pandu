import {
	resetPasswordReset,
	resetStore,
} from "@web/routes/_public/atur-ulang-kata-sandi/_stores/reset-store.ts"
import { afterEach, describe, expect, it } from "vitest"
import { captureResetLink, readResetLink } from "../reset-link.ts"

afterEach(resetPasswordReset)

function thrownBy(location: { hash: string; searchStr: string }): unknown {
	try {
		captureResetLink(location)
	} catch (error) {
		return error
	}
	return null
}

describe("readResetLink", () => {
	it("membaca token dari fragmen", () => {
		expect(readResetLink("token=abc", "")).toEqual({ found: true, token: "abc" })
	})

	it("masih menerima token di query", () => {
		expect(readResetLink("", "?token=abc")).toEqual({ found: true, token: "abc" })
	})

	it("mendahulukan fragmen", () => {
		expect(readResetLink("token=baru", "?token=lama")).toEqual({ found: true, token: "baru" })
	})

	it.each(["token=", "token=%20%20"])("menganggap token kosong sebagai rusak: %s", (hash) => {
		expect(readResetLink(hash, "")).toEqual({ found: true, token: null })
	})

	it.each([
		["", ""],
		["data", ""],
		["", "?lain=1"],
	])("tidak menemukan apa pun pada %j dan %j", (hash, search) => {
		expect(readResetLink(hash, search)).toEqual({ found: false })
	})
})

describe("captureResetLink", () => {
	it("menyimpan token lalu mengalihkan ke alamat bersih tanpa menambah riwayat", () => {
		const thrown = thrownBy({ hash: "token=abc", searchStr: "" })
		expect(thrown).toMatchObject({
			options: {
				to: "/atur-ulang-kata-sandi",
				replace: true,
				search: {},
				hash: "",
			},
		})
		expect(resetStore.get()).toEqual({ token: "abc", status: "form" })
	})

	it("diam saja pada alamat bersih agar token yang tersimpan tidak hilang", () => {
		thrownBy({ hash: "token=abc", searchStr: "" })
		expect(thrownBy({ hash: "", searchStr: "" })).toBeNull()
		expect(resetStore.get().token).toBe("abc")
	})
})
