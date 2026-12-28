use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{W}").and(TAP),
        prevention::prevent_the_next_damage_to_first_target::<2>,
        "{2}{W}, {T}: Prevent the next 2 damage that would be dealt to any target this turn.",
    )
    .targets(&[targets::ANY])],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 2 damage that would be dealt to any target this turn.")],
    ..oracle::TREEFOLK_HEALER
};
