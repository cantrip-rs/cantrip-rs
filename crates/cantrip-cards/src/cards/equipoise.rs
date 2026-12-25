use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets, triggers};
use cantrip_oracle as oracle;

/// "For each land target player controls in excess of the number you control, choose a land that player controls, then the
/// chosen permanents phase out. Repeat this process for artifacts and creatures." (CR 608.2c, 702.26b): each process counts what
/// is there once the one before is done, so an artifact land or artifact creature that phased out is counted no more.
fn even_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    for kind in [CardType::Land, CardType::Artifact, CardType::Creature] {
        let of_kind = |g: &dyn Game, player| -> Vec<ObjectId> {
            g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(kind)).collect()
        };
        let theirs = of_kind(g, player);
        let excess = theirs.len().saturating_sub(of_kind(g, you).len());
        if excess > 0 {
            let rule = select::cards(select::as_many_as_can(count_u32(excess)));
            let chosen = choose::select(g, you, item.object, Purpose::Choose, theirs, rule)?;
            g.phase_out(&chosen);
        }
        g.end_sentence();
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        even_out,
        "At the beginning of your upkeep, for each land target player controls in excess of the number you control, choose a land that player controls, then the chosen permanents phase out. Repeat this process for artifacts and creatures.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::EQUIPOISE
};
