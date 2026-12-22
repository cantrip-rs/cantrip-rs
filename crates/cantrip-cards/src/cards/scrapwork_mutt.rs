use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, |g, item| effects::may_discard_to_draw(g, item, 1), "When this creature enters, you may discard a card. If you do, draw a card."),
        unearth::ability(mana("{1}{R}"), "Unearth {1}{R}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::SCRAPWORK_MUTT
};
