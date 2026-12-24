use cantrip_api::*;
use cantrip_mechanics::{clash, damage_target, targets};
use cantrip_oracle as oracle;

/// "Lash Out deals 3 damage to target creature. Clash with an opponent. If you win, Lash Out deals 3 damage to that creature's
/// controller" (CR 120.3, 701.30). The creature's controller is read before the damage, since the creature may die of it.
fn damage_and_clash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    damage_target(g, item, 0, 3);
    if clash::with_an_opponent(g, item)?.won {
        g.damage(item.object, Target::Player(controller), 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], damage_and_clash), ..oracle::LASH_OUT };
