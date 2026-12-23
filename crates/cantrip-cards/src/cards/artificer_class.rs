use cantrip_api::*;
use cantrip_mechanics::{class, copy, cost_reduction, library, targets, triggers};
use cantrip_oracle as oracle;

fn artifact(chars: &Chars) -> bool {
    chars.is(CardType::Artifact)
}

/// "The first artifact spell you cast each turn costs {1} less to cast" (CR 601.2f, 118.7): generic mana only, and an artifact
/// spell cast earlier this turn makes this one not the first.
fn first_artifact_costs_one_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    cost_reduction::first_spell_you_cast_each_turn(q, source, player, costed, 1, artifact)
}

/// "When this Class becomes level 2, reveal cards from the top of your library until you reveal an artifact card. Put that card into
/// your hand and the rest on the bottom of your library in a random order" (CR 701.20, 717.2a). Nothing is optional, so nothing is asked.
fn reveal_an_artifact_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::reveal_until_to_hand_rest_to_bottom(g, item.controller, &|q, card| q.chars(card).is(CardType::Artifact));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        class::level_two("{1}{U}", "{1}{U}: Level 2"),
        triggered(
            class::BECOMES_LEVEL_TWO,
            reveal_an_artifact_to_hand,
            "When this Class becomes level 2, reveal cards from the top of your library until you reveal an artifact card. Put that card into your hand and the rest on the bottom of your library in a random order.",
        ),
        class::level_three("{5}{U}", "{5}{U}: Level 3"),
        triggered(
            triggers::YOUR_END_STEP,
            copy::create_token_copy_of_target,
            "At the beginning of your end step, create a token that's a copy of target artifact you control.",
        )
        .targets(&[targets::ARTIFACT_YOU_CONTROL])
        .only_if(class::level_at_least::<3>),
    ],
    cost_changes: &[first_artifact_costs_one_less],
    ..oracle::ARTIFICER_CLASS
};
