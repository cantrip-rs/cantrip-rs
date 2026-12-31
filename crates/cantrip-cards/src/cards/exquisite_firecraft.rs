use cantrip_api::*;
use cantrip_mechanics::{effects, spell_mastery, targets};
use cantrip_oracle as oracle;

/// "Spell mastery - If there are two or more instant and/or sorcery cards in your graveyard, this spell can't be countered."
/// (CR 207.2c, 101.2, 701.6a): asked as something would counter it, while it is on the stack and so not among them.
fn mastery(q: &dyn Query, asker: &Asker) -> bool {
    spell_mastery(q, asker.controller)
}

/// "Exquisite Firecraft deals 4 damage to any target." (CR 120.3, 115.4)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<4>),
    uncounterable_if: &[mastery],
    ..oracle::EXQUISITE_FIRECRAFT
};
