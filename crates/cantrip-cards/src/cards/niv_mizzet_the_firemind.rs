use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(
            triggers::YOU_DRAW_A_CARD,
            effects::damage_first_target::<1>,
            "Whenever you draw a card, Niv-Mizzet deals 1 damage to any target.",
        )
        .targets(&[targets::ANY]),
        ability(TAP, |g, item| effects::draw(g, item, 1), "{T}: Draw a card."),
    ],
    ..oracle::NIV_MIZZET_THE_FIREMIND
};
