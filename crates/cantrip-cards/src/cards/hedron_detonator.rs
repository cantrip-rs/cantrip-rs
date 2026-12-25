use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, targets::filters, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::ARTIFACT_YOU_CONTROL_ENTERS,
            effects::damage_first_target::<1>,
            "Whenever an artifact you control enters, this creature deals 1 damage to target opponent.",
        )
        .targets(&[targets::OPPONENT]),
        ability(
            cost("{T}").and(sacrifice(2, filters::artifact)),
            library::exile_top_card_play_this_turn,
            "{T}, Sacrifice two artifacts: Exile the top card of your library. You may play that card this turn.",
        ),
    ],
    ..oracle::HEDRON_DETONATOR
};
