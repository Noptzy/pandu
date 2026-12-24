const PHOTO_FOLDER = "/menu"

const PHOTOS = new Map([
	["croffle", "croffle"],
	["dessert box", "dessert-box"],
	["dimsum", "dimsum"],
	["dimsum ayam", "dimsum"],
	["es kopi aren", "kopi-susu-gelas"],
	["es kopi susu", "es-kopi-susu"],
	["es kopi susu gula aren", "kopi-susu-gelas"],
	["kopi susu gula aren", "kopi-susu-gelas"],
	["pisang goreng", "pisang-goreng"],
	["pisang goreng keju", "pisang-goreng"],
	["rice bowl ayam", "rice-bowl-ayam"],
	["seblak", "seblak"],
])

export function menuPhoto(name: string): string | null {
	const file = PHOTOS.get(name.trim().toLowerCase().replaceAll(/\s+/g, " "))
	return file ? `${PHOTO_FOLDER}/${file}.webp` : null
}
