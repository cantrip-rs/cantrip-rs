use cantrip_api::*;
use cantrip_mechanics::{effects::this_gains_deathtouch, triggers::YOU_GAIN_LIFE};
use cantrip_oracle as oracle;

/// "Whenever you gain life, this creature gains deathtouch until end of turn" (CR 603.2, 702.2b, 611.2a): each life gain of its
/// controller, the creature being this one. Deathtouch lasts until the turn ends.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_GAIN_LIFE,
        this_gains_deathtouch,
        "Whenever you gain life, this creature gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy it.)",
    )],
    ..oracle::NIRKANA_ASSASSIN
};
