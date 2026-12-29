use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target spell or creature to its owner's hand." (CR 400.3, 115.1): a returned spell was not countered (CR 701.6a), so one that
/// can't be countered goes back too; it has left the stack and does not resolve.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL_OR_CREATURE], effects::return_first_target_spell_or_permanent_to_hand),
    ..oracle::UNSUBSTANTIATE
};
