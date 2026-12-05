use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::CREATURE_YOU_CONTROL_DIES};
use cantrip_oracle as oracle;

/// "Whenever a creature you control dies, you gain 1 life and draw a card." A leaves-the-battlefield trigger that looks back
/// in time (CR 603.6c, 603.10a): it triggers once for each creature its controller controlled as it died, tokens included,
/// and for each one dying as the Reclamation leaves the battlefield with them (ruling 2019-07-12). The life first, then the
/// card, as the sentence reads (CR 119.3, 121.1).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_YOU_CONTROL_DIES,
        effects::gain_life_then_draw::<1, 1>,
        "Whenever a creature you control dies, you gain 1 life and draw a card.",
    )],
    ..oracle::MOLDERVINE_RECLAMATION
};
