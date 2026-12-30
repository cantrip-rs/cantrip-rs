use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent the next 4 damage that would be dealt to any target this turn" (CR 615.7): a shield on the target.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], prevention::prevent_the_next_damage_to_first_target::<4>),
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 4 damage that would be dealt to any target this turn.")],
    ..oracle::MENDING_HANDS
};
