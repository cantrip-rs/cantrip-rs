use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Discard a card at random: This creature gets +1/+0 and gains first strike until end of turn." (CR 602.2): the
/// random discard is the cost, paid as the ability is activated; the pump and first strike are one effect on this creature
/// until the end of the turn (CR 611.2a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards_at_random(1),
        effects::this_gets_and_gains_first_strike::<1, 0>,
        "Discard a card at random: This creature gets +1/+0 and gains first strike until end of turn.",
    )],
    ..oracle::PARDIC_LANCER
};
