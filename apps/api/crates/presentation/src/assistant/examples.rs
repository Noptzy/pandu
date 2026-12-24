use serde_json::{Value, json};

pub const STREAM: &str = concat!(
    "event: conversation\n",
    "data: {\"conversationId\":\"5b0d7f7e-2f7a-4f4e-9a55-1f2c7e0a9b11\"}\n\n",
    "event: plan\n",
    "data: {\"steps\":[{\"id\":\"s1\",\"title\":\"Cari wilayah\"},{\"id\":\"s2\",\"title\":\"Minta persetujuanmu\"}]}\n\n",
    "event: step\n",
    "data: {\"id\":\"s1\",\"status\":\"done\",\"detail\":\"2 kecamatan ditemukan di Kota Bandung\",\"map\":{\"mode\":\"kopi\",\"select\":null,\"compare\":[2,13]}}\n\n",
    "event: approval\n",
    "data: {\"approvalId\":\"3f1c7a52-9d1e-4b86-a0c4-5e2f8b71d9a3\",\"kind\":\"save_watchlist\",\"title\":\"Simpan Coblong ke daftar incaran\",\"description\":\"Coblong akan masuk daftar incaran setelah kamu setuju\",\"details\":[{\"label\":\"Area\",\"value\":\"Coblong\"}]}\n\n",
    "event: answer\n",
    "data: {\"text\":\"Coblong paling cocok untuk kedai kopi.\",\"mode\":\"local\"}\n\n",
);

const COMPARE: &str = "Bandingkan Coblong dan Lengkong untuk kedai kopi";
const ASKED_AT: &str = "2026-12-18T09:00:00Z";

pub fn conversations() -> Value {
    json!({ "data": [{
        "id": "5b0d7f7e-2f7a-4f4e-9a55-1f2c7e0a9b11",
        "title": COMPARE,
        "waiting": true,
        "updatedAt": ASKED_AT
    }] })
}

pub fn turns() -> Value {
    json!({ "data": [{
        "id": "8a4d2c61-7b0f-4e39-95a8-1c6f3d20e7b4",
        "question": COMPARE,
        "answer": "Coblong paling cocok untuk kedai kopi.",
        "mode": "local",
        "steps": [{
            "title": "Membandingkan hasilnya",
            "status": "done",
            "detail": "Ditandai A, B di peta"
        }],
        "map": { "mode": "kopi", "select": null, "compare": [2, 13] },
        "production": [],
        "approvals": [],
        "createdAt": ASKED_AT
    }] })
}
