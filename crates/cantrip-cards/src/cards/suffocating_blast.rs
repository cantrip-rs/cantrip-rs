use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell and Suffocating Blast deals 3 damage to target creature." (CR 701.6a, 120.3): each target is judged on its own as
/// this resolves (CR 608.2b), so either half happens without the other.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    damage_target(g, item, 1, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL, targets::CREATURE], effect),
    ..oracle::SUFFOCATING_BLAST
};
