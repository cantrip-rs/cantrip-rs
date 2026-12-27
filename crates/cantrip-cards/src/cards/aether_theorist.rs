use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, you get {E}{E}{E} (three energy counters)." (CR 603.6a, 107.14).
/// "{T}, Pay {E}: Scry 1." (CR 602.2, 701.22): the tap and one energy counter are the whole cost; the scry resolves after it.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<3>, "When this creature enters, you get {E}{E}{E} (three energy counters)."),
        ability(TAP.and(Cost::pay_energy(1)), |g, item| effects::scry(g, item, 1), "{T}, Pay {E}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)"),
    ],
    ..oracle::AETHER_THEORIST
};
