use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, effects::ask_may, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SacrificeToMakeDiscard", "sacrifice this creature to make that player discard a card for each poison counter they have?", "Chosen as Whispering Specter's ability resolves", "Sacrifice", "Don't");

/// "You may sacrifice it. If you do, that player discards a card for each poison counter they have." The choice is made as the
/// ability resolves (CR 608.2d) and is not offered when its controller can't sacrifice this creature (CR 701.21a). After a sacrifice
/// that happened, the player dealt the damage - the trigger's subject - chooses that many cards, or discards the whole hand if it is
/// smaller (CR 701.9b, 609.3).
fn sacrifice_to_make_that_player_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(victim) = item.subject else { return Ok(()) };
    let you = item.controller;
    if g.can_sacrifice(you, item.object) && ask_may(g, you, item.object, Purpose::Ask(&ASK))? && !g.sacrifice(you, &[item.object]).is_empty() {
        let poison = g.state().player(victim).poison();
        discard_chosen(g, victim, item.object, poison)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        sacrifice_to_make_that_player_discard,
        "Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, that player discards a card for each poison counter they have.",
    )],
    ..oracle::WHISPERING_SPECTER
};
