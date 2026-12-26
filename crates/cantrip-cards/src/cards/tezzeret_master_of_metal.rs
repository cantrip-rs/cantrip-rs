use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, library, targets};
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal an artifact card" (CR 701.20a).
fn reveal_until_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::reveal_until_to_hand_rest_to_bottom(g, item.controller, &|q, id| q.chars(id).is(CardType::Artifact));
    Ok(())
}

/// "Target opponent loses life equal to the number of artifacts you control" (CR 119.3), counted as the ability resolves.
fn target_loses_life_for_your_artifacts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let artifacts = artifacts_you_control(g, item.controller) as i32;
    if let Some(player) = targets::player(g, item, 0) {
        g.lose_life(player, artifacts);
    }
    Ok(())
}

/// "Gain control of all artifacts and creatures target opponent controls" (CR 611.2c, 613.1b): those that player controls as the
/// ability resolves, for as long as the game lasts.
fn take_their_artifacts_and_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let taken: Vec<ObjectId> = g
        .permanents_of(player)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Artifact) || chars.is(CardType::Creature)
        })
        .collect();
    g.gain_control_of_all(item.object, &taken, item.controller, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            reveal_until_an_artifact,
            "+1: Reveal cards from the top of your library until you reveal an artifact card. Put that card into your hand and the rest on the bottom of your library in a random order.",
        ),
        ability(
            loyalty(-3),
            target_loses_life_for_your_artifacts,
            "\u{2212}3: Target opponent loses life equal to the number of artifacts you control.",
        )
        .targets(&[targets::OPPONENT]),
        ability(
            loyalty(-8),
            take_their_artifacts_and_creatures,
            "\u{2212}8: Gain control of all artifacts and creatures target opponent controls.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::TEZZERET_MASTER_OF_METAL
};
