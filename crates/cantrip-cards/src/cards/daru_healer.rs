use cantrip_api::*;
use cantrip_mechanics::{morph, prevention, targets};
use cantrip_oracle as oracle;

/// "{T}: Prevent the next 1 damage that would be dealt to any target this turn" (CR 615.1, 615.7, 602.2): the target is chosen on
/// activation, and the shield lasts only this turn. Morph {W} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{W}")), "Morph {W}")],
    abilities: &[ability(
        TAP,
        prevention::prevent_the_next_damage_to_first_target::<1>,
        "{T}: Prevent the next 1 damage that would be dealt to any target this turn.",
    )
    .targets(&[targets::ANY])],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 1 damage that would be dealt to any target this turn.")],
    ..oracle::DARU_HEALER
};
