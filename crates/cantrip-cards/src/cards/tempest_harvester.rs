use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, you get {E}{E}" (CR 603.6a, 107.14) and "{T}, Pay {E}: Draw a card, then discard a card." (CR 602.2):
/// the tap and one energy counter are the cost, and the loot (draw, then discard) is the effect.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        ability(TAP.and(Cost::pay_energy(1)), effects::loot, "{T}, Pay {E}: Draw a card, then discard a card."),
    ],
    ..oracle::TEMPEST_HARVESTER
};
