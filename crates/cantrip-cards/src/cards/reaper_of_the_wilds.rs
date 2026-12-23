use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::ANOTHER_CREATURE_DIES,
            effects::scry_one,
            "Whenever another creature dies, scry 1.",
        ),
        ability(cost("{B}"), effects::this_gains_deathtouch, "{B}: This creature gains deathtouch until end of turn."),
        ability(
            cost("{1}{G}"),
            |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::Hexproof),
            "{1}{G}: This creature gains hexproof until end of turn.",
        ),
    ],
    ..oracle::REAPER_OF_THE_WILDS
};
