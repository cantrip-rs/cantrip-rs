use cantrip_api::*;
use cantrip_mechanics::targets::{self, filters};
use cantrip_mechanics::{effects, library, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    skip_steps: &[SkipStep { applies: statics::skip_your_draw_step, step: Step::Draw }],
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            |g, item| library::look_at_top_take_one_rest_to_graveyard(g, item.controller, item.object, 3),
            "At the beginning of your upkeep, look at the top three cards of your library. Put one of them into your hand and the rest into your graveyard.",
        ),
        ability(
            cost("{B}, {T}").and(measured(&pay::chosen::EXILE_FROM_GRAVEYARD, filters::any)),
            effects::target_creature_gets_x_times::<-1, -1>,
            "{B}, {T}, Exile X cards from your graveyard: Target creature gets -X/-X until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::TAIGAM_SIDISIS_HAND
};
