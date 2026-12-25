use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::sacrifice_this_unless_you_sacrifice_a_land,
            "At the beginning of your upkeep, sacrifice The Gitrog Monster unless you sacrifice a land.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::land_cards_put_into_your_graveyard),
            |g, item| effects::draw(g, item, 1),
            "Whenever one or more land cards are put into your graveyard from anywhere, draw a card.",
        )
        .once_per_batch(),
    ],
    // "You may play an additional land on each of your turns." (CR 305.2)
    play_rules: &[PlayRule::ExtraLandPlays(1)],
    ..oracle::THE_GITROG_MONSTER
};
