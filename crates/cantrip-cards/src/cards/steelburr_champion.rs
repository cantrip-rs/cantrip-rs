use cantrip_api::*;
use cantrip_mechanics::{effects, offspring, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: Some(offspring::kicker(mana("{1}{W}"))),
    abilities: &[
        offspring::trigger("Offspring {1}{W} (You may pay an additional {1}{W} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)"),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_noncreature_spell),
            effects::plus_one_counter_on_this,
            "Whenever an opponent casts a noncreature spell, put a +1/+1 counter on this creature.",
        ),
    ],
    ..oracle::STEELBURR_CHAMPION
};
