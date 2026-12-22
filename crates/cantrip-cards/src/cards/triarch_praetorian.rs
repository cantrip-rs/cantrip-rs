use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS_FROM_A_GRAVEYARD, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS_FROM_A_GRAVEYARD,
            effects::draw_two_cards_and_lose_2_life,
            "Dynastic Codes \u{2014} When this creature enters from a graveyard, you draw two cards and you lose 2 life.",
        ),
        unearth::ability(mana("{4}{B}"), "Unearth {4}{B}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::TRIARCH_PRAETORIAN
};
