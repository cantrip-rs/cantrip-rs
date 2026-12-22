use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DRAW_A_CARD,
            effects::this_gets::<2, 2>,
            "Whenever you draw a card, this creature gets +2/+2 until end of turn.",
        ),
    ],
    ..oracle::BURLFIST_OAK
};
