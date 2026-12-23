use cantrip_api::*;
use cantrip_mechanics::{sacrifice_one_of, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of each player's end step, that player sacrifices an untapped land of their choice." (CR 701.21a, 513.1):
/// the eligible lands are the untapped lands the player controls, and the player is not asked when they have one or none, so
/// a tapped land is never sacrificed. Stoneshaker Shaman itself is not a land.
fn player_sacrifices_an_untapped_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let eligible: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Land) && !g.obj(id).tapped).collect();
    sacrifice_one_of(g, player, item.object, 1, eligible)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_END_STEP,
        player_sacrifices_an_untapped_land,
        "At the beginning of each player's end step, that player sacrifices an untapped land of their choice.",
    )],
    ..oracle::STONESHAKER_SHAMAN
};
