use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS, effects::damage_each_opponent_n::<1>, "Whenever another creature you control enters, this creature deals 1 damage to each opponent."),
        unearth::ability(mana("{R}"), "Unearth {R}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::MOLTEN_GATEKEEPER
};
