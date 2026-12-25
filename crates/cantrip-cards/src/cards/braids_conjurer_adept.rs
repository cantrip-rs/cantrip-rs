use cantrip_api::*;
use cantrip_mechanics::{hand, triggers::EACH_PLAYERS_UPKEEP};
use cantrip_oracle as oracle;

/// "At the beginning of each player's upkeep, that player may put an artifact, creature, or land card from their hand onto the
/// battlefield." The player is the one whose upkeep it is (`StackItem::subject`), fixed as it triggers; the card enters untapped
/// (CR 608.2d), and a land put this way is not played, so it uses no land drop (CR 305.4).
fn upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    hand::may_put_onto_battlefield(g, player, item.object, |c| c.is(CardType::Artifact) || c.is(CardType::Creature) || c.is(CardType::Land))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EACH_PLAYERS_UPKEEP,
        upkeep,
        "At the beginning of each player's upkeep, that player may put an artifact, creature, or land card from their hand onto the battlefield.",
    )],
    ..oracle::BRAIDS_CONJURER_ADEPT
};
