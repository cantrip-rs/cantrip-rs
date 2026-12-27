use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, you get six {E} (energy counters)." (CR 603.6a, 107.14).
/// "Pay {E}{E}{E}{E}: Return this creature to its owner's hand." (CR 602.2, 400.3): the four counters are the cost, and the
/// effect is `effects::return_this_to_hand`.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<6>, "When this creature enters, you get six {E} (energy counters)."),
        ability(Cost::pay_energy(4), effects::return_this_to_hand, "Pay {E}{E}{E}{E}: Return this creature to its owner's hand."),
    ],
    ..oracle::AETHERTIDE_WHALE
};
