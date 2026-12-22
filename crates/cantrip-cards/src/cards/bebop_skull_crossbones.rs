use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Draw", "draw cards equal to the number of counters on Bebop?", "If you do, you lose that much life", "Draw cards", "Don't draw");

/// "You may draw X cards, where X is the number of counters on Bebop. If you do, you lose X life." (CR 121.1, 122.1, 119.3): X is
/// worked out once, as the ability resolves (CR 608.2h), from counters of every kind, of Bebop as it last was if it has left the
/// battlefield. Drawing no cards is not a draw (CR 121.2), so with no counters nothing is asked.
fn may_draw_x_and_lose_x_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = effects::counters_on(g, item.object);
    if x == 0 || !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    g.draw(item.controller, x);
    g.lose_life(item.controller, x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Rocksteady, Mutant Marauder", "Partner with Rocksteady, Mutant Marauder (When this creature enters, target player may put Rocksteady into their hand from their library, then shuffle.)"),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            may_draw_x_and_lose_x_life,
            "Whenever Bebop deals combat damage to a player, you may draw X cards, where X is the number of counters on Bebop. If you do, you lose X life.",
        ),
    ],
    ..oracle::BEBOP_SKULL_CROSSBONES
};
