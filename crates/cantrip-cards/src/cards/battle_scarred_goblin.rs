use cantrip_api::*;
use cantrip_mechanics::rampage;
use cantrip_oracle as oracle;

/// "It deals 1 damage to each creature blocking it" (CR 120.3): the creatures blocking this one as the trigger resolves, or that were
/// blocking it when it left the battlefield (CR 608.2h), all at once.
fn one_to_each_creature_blocking_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    rampage::damage_each_creature_blocking(g, item.object, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        one_to_each_creature_blocking_it,
        "Whenever this creature becomes blocked, it deals 1 damage to each creature blocking it.",
    )],
    ..oracle::BATTLE_SCARRED_GOBLIN
};
