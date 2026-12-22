use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_LEAVES, |g, item| effects::gain_life(g, item, 2), "When this creature leaves the battlefield, you gain 2 life."),
        unearth::ability(mana("{3}{W}"), "Unearth {3}{W}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::TOCASIAS_ONULET
};
