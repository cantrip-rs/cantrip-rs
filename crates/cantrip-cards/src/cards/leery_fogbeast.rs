use cantrip_api::*;
use cantrip_mechanics::{prevention, rampage};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        prevention::all_combat_damage_listed_first_this_turn,
        "Whenever this creature becomes blocked, prevent all combat damage that would be dealt this turn.",
    )],
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt this turn.")],
    ..oracle::LEERY_FOGBEAST
};
