use pandu_domain::area::Profile;
use pandu_domain::ports::Clock;
use pandu_domain::user::Account;
use pandu_domain::watchlist::{SavedBy, WatchlistItem};
use uuid::Uuid;

use crate::decision_world::{DecisionPorts, decision_ports, pending_record, save_watchlist};

pub const SEEDED_APPROVAL_ID: Uuid = Uuid::from_u128(0x3f1c_7a52_9d1e_4b86_a0c4_5e2f_8b71_d9a3);
pub const SEEDED_WATCHLIST_ID: Uuid = Uuid::from_u128(0x8a4d_2c61_7b0f_4e39_95a8_1c6f_3d20_e7b4);
pub const SEEDED_AREA_ID: i16 = 1;

#[must_use]
pub fn seeded_decisions(owner: &Account) -> DecisionPorts {
    let ports = decision_ports();
    let user_id = owner.user.id();
    let business_id = owner.business.id();
    let name = owner.user.name().as_str();
    let ports = DecisionPorts {
        approvals: ports.approvals.named(user_id, name),
        watchlist: ports.watchlist.named(user_id, name),
        ..ports
    };
    ports.approvals.seed(pending_record(
        &ports,
        SEEDED_APPROVAL_ID,
        business_id,
        save_watchlist(3),
    ));
    ports.watchlist.seed(WatchlistItem {
        id: SEEDED_WATCHLIST_ID,
        business_id,
        area_id: SEEDED_AREA_ID,
        profile: Profile::Coffee,
        note: None,
        saved_by: SavedBy::Owner,
        saved_by_user: user_id,
        created_at: ports.clock.now(),
    });
    ports
}
