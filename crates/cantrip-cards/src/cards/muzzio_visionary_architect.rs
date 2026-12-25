use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// The greatest mana value among the artifacts `player` controls (CR 202.3), as the permanents are now: no artifact is 0.
fn greatest_mana_value_among_artifacts_you_control(q: &dyn Query, player: PlayerId) -> u32 {
    q.permanents_of(player)
        .into_iter()
        .filter(|&id| q.chars(id).is(CardType::Artifact))
        .map(|id| q.mana_value(id))
        .max()
        .unwrap_or(0)
}

/// "{3}{U}, {T}: Look at the top X cards of your library, where X is the greatest mana value among artifacts you control. You
/// may put an artifact card from among them onto the battlefield. Put the rest on the bottom of your library in any order."
/// (CR 608.2c, 401.4): X is counted as the ability resolves, so an artifact that enters or leaves in response is counted as it
/// then is. With no artifact, or only mana value 0 ones, X is 0 and nothing is looked at; the card chosen enters under the
/// player's control, and the rest go to the bottom in the order the player arranges them.
fn look_at_top_put_artifact_onto_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let x = greatest_mana_value_among_artifacts_you_control(g, player) as usize;
    library::look_at_top_onto_battlefield_select(g, player, item.object, x, select::ARTIFACT_CARD, false, library::Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{U}").and(TAP),
        look_at_top_put_artifact_onto_battlefield,
        "{3}{U}, {T}: Look at the top X cards of your library, where X is the greatest mana value among artifacts you control. You may put an artifact card from among them onto the battlefield. Put the rest on the bottom of your library in any order.",
    )],
    ..oracle::MUZZIO_VISIONARY_ARCHITECT
};
