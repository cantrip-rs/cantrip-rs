use cantrip_api::*;
use cantrip_mechanics::library::look_for_a_creature_with_power_at_most;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Look at the top four cards of your library. You may reveal a creature card with power 2 or less from among them and put it
/// into your hand. Put the rest on the bottom of your library in a random order." (CR 401.4, 701.20, 208.1): the power is read
/// through the card's own characteristics (CR 613).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look_for_a_creature_with_power_at_most::<4, 2>,
        "When this creature enters, look at the top four cards of your library. You may reveal a creature card with power 2 or less from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::MILITIA_BUGLER
};
