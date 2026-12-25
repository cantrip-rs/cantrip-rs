use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], prevention::prevent_the_next_damage_to_first_target::<3>),
    splice: Some(Splice::onto_arcane(cost("{1}{W}"))),
    // "You gain life equal to the damage prevented this way", as each damage event is prevented.
    granted_preventions: &[GrantedPreventionDef {
        gain_prevented: true,
        text: "Prevent the next 3 damage that would be dealt to any target this turn. You gain life equal to the damage prevented this way.",
        ..prevention::ANY_DAMAGE
    }],
    ..oracle::CANDLES_GLOW
};
