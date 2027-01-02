use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, werewolves};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell),
            |g, item| effects::damage_that_player(g, item, 2),
            "Whenever an opponent casts a spell, this creature deals 2 damage to that player.",
        ),
        werewolves::TRANSFORM_AFTER_TWO_SPELLS,
    ],
    ..oracle::TOVOLARS_MAGEHUNTER
};

pub static CARD: CardDef = CardDef { abilities: &[werewolves::TRANSFORM_AFTER_NO_SPELLS], back: Some(&BACK), ..oracle::MONDRONEN_SHAMAN };
