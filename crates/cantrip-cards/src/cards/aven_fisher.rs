use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying (This creature can't be blocked except by creatures with flying or reach.)",
    ],
    abilities: &[
        triggered(THIS_DIES, effects::may_draw_a_card, "When this creature dies, you may draw a card."),
    ],
    ..oracle::AVEN_FISHER
};
