use cantrip_api::*;
use cantrip_mechanics::triggers::EACH_END_STEP;
use cantrip_mechanics::{effects, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of the end step, sacrifice this creature." Every end step, any player's (CR 513.1, 603.2).
        triggered(EACH_END_STEP, effects::sacrifice_self, "At the beginning of the end step, sacrifice this creature."),
        unearth::ability(mana("{4}{R}"), "Unearth {4}{R}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::HELLS_THUNDER
};
