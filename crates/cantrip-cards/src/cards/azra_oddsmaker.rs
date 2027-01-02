use cantrip_api::*;
use cantrip_mechanics::{choose, delayed, effects, select, triggers};
use cantrip_oracle as oracle;

/// "You may discard a card. If you do, choose a creature. Whenever that creature deals combat damage to a player this turn, you
/// draw two cards." (CR 608.2d, 118.12, 603.7): any creature on the battlefield, chosen and not targeted; the delayed ability
/// watches it for the rest of the turn, whoever controls it.
fn discard_then_watch_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_discard_a_card(g, item)? {
        return Ok(());
    }
    let creatures = effects::creatures_on_the_battlefield(g);
    let chosen = choose::select(g, item.controller, item.object, Purpose::Choose, creatures, select::creature_permanents(select::exactly(1)))?;
    if let Some(&creature) = chosen.first() {
        delayed::this_turn(g, item, creature);
    }
    Ok(())
}

fn draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        discard_then_watch_a_creature,
        "At the beginning of combat on your turn, you may discard a card. If you do, choose a creature. Whenever that creature deals combat damage to a player this turn, you draw two cards.",
    )],
    delayed: &[triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER, draw_two, "Whenever that creature deals combat damage to a player this turn, you draw two cards.")],
    ..oracle::AZRA_ODDSMAKER
};
