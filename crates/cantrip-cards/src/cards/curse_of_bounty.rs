use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever enchanted player is attacked, untap all nonland permanents you control. Each opponent attacking that player
/// untaps all nonland permanents they control." (CR 506.2, 701.26b): each player the helper names, as the ability resolves,
/// untaps their own nonland permanents.
fn untap_nonland_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for p in effects::controller_and_each_opponent_attacking_enchanted_player(g, item) {
        let nonland: Vec<ObjectId> = g.permanents_of(p).into_iter().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
        g.untap_together(&nonland);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYER_ATTACKED,
        untap_nonland_permanents,
        "Whenever enchanted player is attacked, untap all nonland permanents you control. Each opponent attacking that player untaps all nonland permanents they control.",
    )
    .once_per_batch()],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_BOUNTY
};
