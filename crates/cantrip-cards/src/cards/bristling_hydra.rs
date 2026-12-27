use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, you get {E}{E}{E} (three energy counters)." (CR 603.6a, 107.14).
/// "Pay {E}{E}{E}: Put a +1/+1 counter on this creature. It gains hexproof until end of turn." (CR 122.1, 611.2a): the counters are the
/// whole cost, and the shared helper puts the counter on this creature and gives it hexproof for the rest of the turn.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<3>, "When this creature enters, you get {E}{E}{E} (three energy counters)."),
        ability(
            Cost::pay_energy(3),
            effects::plus_one_counters_on_this_that_gains_until_end_of_turn::<1, { Keywords::of(&[Keyword::Hexproof]).0 }>,
            "Pay {E}{E}{E}: Put a +1/+1 counter on this creature. It gains hexproof until end of turn.",
        ),
    ],
    ..oracle::BRISTLING_HYDRA
};
