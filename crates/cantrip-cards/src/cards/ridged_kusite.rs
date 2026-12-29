use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}{B}, {T}, Discard a card: Target creature gets +1/+0 and gains first strike until end of turn." (CR 602.2, 118.3, 611.2a):
/// the mana, the tap of this creature and the discard are the cost; the target gets +1/+0 and first strike until end of turn.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(TAP).and(discard_cards(1)),
        effects::target_creature_gets_and_gains_first_strike::<1, 0>,
        "{1}{B}, {T}, Discard a card: Target creature gets +1/+0 and gains first strike until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::RIDGED_KUSITE
};
