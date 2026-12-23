use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Tap all lands target player controls" (CR 701.26a, 608.2b): the lands that player controls as it resolves, tapped together;
/// nothing at all if that player is no longer a legal target.
fn tap_all_lands_target_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let lands: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    g.tap_together(&lands);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        tap_all_lands_target_player,
        "When this creature enters, tap all lands target player controls.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::GULF_SQUID
};
