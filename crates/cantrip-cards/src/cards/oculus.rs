use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_DIES, effects::may_draw_a_card, "When this creature dies, you may draw a card."),
    ],
    ..oracle::OCULUS
};
