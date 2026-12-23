use cantrip_api::*;
use cantrip_mechanics::{clash, rampage};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes blocked, clash with an opponent. If you win, this creature deals 4 damage to each creature blocking
/// it" (CR 509.3c, 120.3, 701.30). The creatures blocking it are read as the ability resolves; if this creature has left the
/// battlefield by then, they are those that were blocking it when it left (CR 608.2h). The damage is dealt together.
fn clash_and_damage_blockers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if clash::with_an_opponent(g, item)?.won {
        let hits: Vec<_> = g.creatures_blocking(item.object).into_iter().map(|b| (item.object, Target::Object(b), 4)).collect();
        g.damage_together(&hits);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        clash_and_damage_blockers,
        "Whenever this creature becomes blocked, clash with an opponent. If you win, this creature deals 4 damage to each creature blocking it.",
    )],
    ..oracle::FIRE_JUGGLER
};
