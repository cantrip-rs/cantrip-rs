use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}{R}, {T}, Discard a card: Target creature gets +1/-1 and gains haste until end of turn." (CR 602.2, 118.3, 601.2h): the
/// mana, the tap of this creature and the discard are the cost, paid as it is activated; the target gets +1/-1 and haste.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}").and(TAP).and(discard_cards(1)),
        effects::target_creature_gets_and_gains_haste::<1, -1>,
        "{1}{R}, {T}, Discard a card: Target creature gets +1/-1 and gains haste until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::FLOWSTONE_CHANNELER
};
