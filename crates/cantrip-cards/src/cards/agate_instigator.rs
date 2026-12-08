use cantrip_api::*;
use cantrip_mechanics::{effects, offspring, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: Some(offspring::kicker(mana("{1}{R}"))),
    abilities: &[
        offspring::trigger("Offspring {1}{R} (You may pay an additional {1}{R} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)"),
        triggered(triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS, effects::damage_each_opponent_n::<1>, "Whenever another creature you control enters, this creature deals 1 damage to each opponent."),
    ],
    ..oracle::AGATE_INSTIGATOR
};
