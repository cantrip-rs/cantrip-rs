use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_BLOCKS;
use cantrip_oracle as oracle;

/// "Flash" is a core keyword (CR 702.8), printed in the content JSON.
/// "Whenever this creature blocks, you get {E} (an energy counter)." (CR 509.1, 603.2, 107.14).
/// "{T}, Pay {E}{E}{E}: Draw a card." (CR 602.2, 121.1): the tap and three counters are the whole cost.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_BLOCKS, effects::you_get_energy::<1>, "Whenever this creature blocks, you get {E} (an energy counter)."),
        ability(TAP.and(Cost::pay_energy(3)), effects::draw_a_card, "{T}, Pay {E}{E}{E}: Draw a card."),
    ],
    ..oracle::SHIELDED_AETHER_THIEF
};
