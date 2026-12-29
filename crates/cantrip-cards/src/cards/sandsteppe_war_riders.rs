use cantrip_api::*;
use cantrip_mechanics::{bolster, tokens, triggers};
use cantrip_oracle as oracle;

/// "Bolster X, where X is the number of differently named artifact tokens you control": counted as the ability resolves
/// (CR 608.2h).
fn bolster_the_artifact_tokens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = tokens::differently_named_tokens_you_control(g, item.controller, Some(CardType::Artifact)) as i32;
    bolster::bolster(g, item.controller, item.object, x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        bolster_the_artifact_tokens,
        "At the beginning of combat on your turn, bolster X, where X is the number of differently named artifact tokens you control.",
    )],
    ..oracle::SANDSTEPPE_WAR_RIDERS
};
