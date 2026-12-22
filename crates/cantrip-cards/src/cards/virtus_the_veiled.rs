use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Gorm the Great", "Partner with Gorm the Great (When this creature enters, target player may put Gorm into their hand from their library, then shuffle.)"),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::subject_player_loses_half_their_life,
            "Whenever Virtus deals combat damage to a player, that player loses half their life, rounded up.",
        ),
    ],
    ..oracle::VIRTUS_THE_VEILED
};
