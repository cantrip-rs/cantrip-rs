use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::{self, SQUAD}};
use cantrip_oracle as oracle;

/// "Squad {3}" (CR 702.157a); "Whenever this creature deals combat damage to a player, create a Mutagen token" (CR 111.10).
pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{3}")),
    abilities: &[
        SQUAD,
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            tokens::create_mutagen,
            "Whenever this creature deals combat damage to a player, create a Mutagen token.",
        ),
    ],
    ..oracle::ROADKILL_RODNEY
};
