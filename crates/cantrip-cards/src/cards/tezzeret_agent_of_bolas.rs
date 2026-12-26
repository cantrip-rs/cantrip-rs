use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, effects, library, targets};
use cantrip_oracle as oracle;

/// "Target player loses X life and you gain X life, where X is twice the number of artifacts you control" (CR 119.3, 608.2h): the
/// artifacts are counted once, as the ability resolves.
fn drain_twice_your_artifacts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = 2 * artifacts_you_control(g, item.controller) as i32;
    effects::target_player_loses_life_you_gain_life(g, item, x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            library::look_for_an_artifact_rest_on_the_bottom_in_any_order::<5>,
            "+1: Look at the top five cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in any order.",
        ),
        ability(
            loyalty(-1),
            effects::first_target_becomes_artifact_creature_for_good::<5, 5>,
            "\u{2212}1: Target artifact becomes an artifact creature with base power and toughness 5/5.",
        )
        .targets(&[targets::ARTIFACT]),
        ability(
            loyalty(-4),
            drain_twice_your_artifacts,
            "\u{2212}4: Target player loses X life and you gain X life, where X is twice the number of artifacts you control.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::TEZZERET_AGENT_OF_BOLAS
};
