use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent all damage one or two target creatures would deal this turn" (CR 615.1, 611.2a): an effect about each target still legal.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(1, 2)], prevention::dealt_by_each_target_this_turn),
    granted_preventions: &[prevention::DAMAGE_DEALT_BY.text("Prevent all damage one or two target creatures would deal this turn.")],
    ..oracle::SOUL_PARRY
};
