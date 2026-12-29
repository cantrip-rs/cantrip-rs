use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent all combat damage X target creatures would deal this turn" (CR 615.1, 601.2c): as many targets as the X announced, each still
/// legal getting an effect about it (`dealt_by_each_target_this_turn`, the card's combat-damage prevention).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.counted()], prevention::dealt_by_each_target_this_turn),
    granted_preventions: &[prevention::COMBAT_DAMAGE_DEALT_BY.text("Prevent all combat damage X target creatures would deal this turn.")],
    ..oracle::SERENE_SUNSET
};
