use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "{T}: Prevent the next 1 damage that would be dealt to target player or planeswalker this turn" (CR 615.7): a shield of 1 on the
/// first target, a player or a planeswalker. Oasis prints the same effect for a creature; the card lists `ANY_DAMAGE` first in its
/// `granted_preventions`.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        prevention::prevent_the_next_damage_to_first_target::<1>,
        "{T}: Prevent the next 1 damage that would be dealt to target player or planeswalker this turn.",
    )
    .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    granted_preventions: &[prevention::ANY_DAMAGE.text(
        "Prevent the next 1 damage that would be dealt to target player or planeswalker this turn.",
    )],
    ..oracle::NOBLE_VESTIGE
};
