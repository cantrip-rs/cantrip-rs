use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{1}, Sacrifice this artifact: Draw a card."),
        ability(
            cost("{2}{G}").and(SACRIFICE_THIS),
            |g, item| effects::target_creature_gets_and_gains_then_draw_a_card(g, item, 3, 3, Keyword::Trample),
            "{2}{G}, Sacrifice this artifact: Target creature you control gets +3/+3 and gains trample until end of turn. Draw a card. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL])
        .sorcery_speed(),
    ],
    ..oracle::MAZE_SKULLBOMB
};
