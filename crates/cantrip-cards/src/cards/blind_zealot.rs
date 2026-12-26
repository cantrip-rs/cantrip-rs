use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

static SACRIFICE: Question =
    Question::new("SacrificeBlindZealot", "sacrifice this creature?", "If you do, destroy the chosen creature", "Sacrifice", "Don't sacrifice");

/// "You may sacrifice it. If you do, destroy target creature that player controls" (CR 608.2c-d, 701.21a, 701.8a): the target is chosen
/// as the ability goes on the stack, before anyone knows whether this creature will be sacrificed. "If you do" is no "when you do", so
/// no second ability is made (CR 603.12).
fn sacrifice_and_destroy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // Targets are checked as resolution begins, before the sacrifice.
    let victim = targets::object(g, item, 0);
    if g.can_sacrifice(item.controller, item.object)
        && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&SACRIFICE))?
        && !g.sacrifice(item.controller, &[item.object]).is_empty()
    {
        g.end_sentence();
        if let Some(victim) = victim {
            g.destroy(victim);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        sacrifice_and_destroy,
        "Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, destroy target creature that player controls.",
    )
    .targets(&[target(targets::creature_that_player_controls)])],
    ..oracle::BLIND_ZEALOT
};
