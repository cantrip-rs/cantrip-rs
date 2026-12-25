use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of each player's upkeep, that player untaps a land they control" (CR 503.1a, 608.2d, 701.26): the
/// player whose upkeep it is chooses one land they control as the ability resolves. Not targeted, and nothing happens when
/// that player controls no land.
fn untap_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let lands: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    let chosen = choose::select(g, player, item.object, Purpose::Untap, lands, select::cards(select::exactly(1)))?;
    g.untap_together(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        untap_a_land,
        "At the beginning of each player's upkeep, that player untaps a land they control.",
    )],
    untap_bans: &[targets::filters::land],
    ..oracle::HOKORI_DUST_DRINKER
};
