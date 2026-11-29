use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice The Gitrog Monster unless you sacrifice a land." (CR 118.12, 701.21a): any land
/// its controller controls pays, a land token too; a player with no land is not asked, and The Gitrog Monster goes.
fn sacrifice_unless_you_sacrifice_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, sacrifice(1, targets::filters::land))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            sacrifice_unless_you_sacrifice_a_land,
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
