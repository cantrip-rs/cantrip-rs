use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Sliver spells can't be countered." (CR 101.2, 113.6): a spell on the stack is not a permanent, so the static is `everywhere`,
/// as Lier's "Spells can't be countered." is, and it covers Sliver spells under either player's control.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::spells_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::cant_be_countered,
        "Sliver spells can't be countered.",
    )
    .everywhere()],
    ..oracle::ROOT_SLIVER
};
