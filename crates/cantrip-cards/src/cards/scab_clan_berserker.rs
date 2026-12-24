use cantrip_api::*;
use cantrip_mechanics::{effects, renown, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        renown::renown::<1>("Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)"),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_noncreature_spell),
            |g, item| effects::damage_that_player(g, item, 2),
            "Whenever an opponent casts a noncreature spell, if this creature is renowned, this creature deals 2 damage to that player.",
        )
        .condition(renown::this_is_renowned),
    ],
    ..oracle::SCAB_CLAN_BERSERKER
};
