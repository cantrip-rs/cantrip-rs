use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{1}, Sacrifice this artifact: Draw a card."),
        ability(
            cost("{2}{W}").and(SACRIFICE_THIS),
            |g, item| effects::target_creature_gets_and_gains_then_draw_a_card(g, item, 2, 2, Keyword::Flying),
            "{2}{W}, Sacrifice this artifact: Target creature you control gets +2/+2 and gains flying until end of turn. Draw a card. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL])
        .sorcery_speed(),
    ],
    ..oracle::BASILICA_SKULLBOMB
};
