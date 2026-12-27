use cantrip_api::*;
use cantrip_mechanics::replacements::{exile_if_it_would_die, CREATURE_EXILED_INSTEAD_OF_DYING};
use cantrip_mechanics::{devoid, history, targets};
use cantrip_oracle as oracle;

/// "deals 2 damage to target creature, 3 damage to another target creature, and 4 damage to a third target creature. If a creature
/// dealt damage this way would die this turn, exile it instead." The three are dealt damage at the same time, an illegal target
/// none (CR 608.2b), and only a creature actually dealt damage (CR 120.3) gets the replacement, as
/// `damage_each_creature_exile_those_that_would_die` does.
fn damage_three_creatures_exile_those_that_would_die(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.history().head() as usize;
    let hits: Vec<(ObjectId, Target, u32)> = [2u32, 3, 4]
        .into_iter()
        .enumerate()
        .filter(|&(slot, _)| g.target_legal(item, slot))
        .map(|(slot, amount)| (item.object, g.state().target(item, slot), amount))
        .collect();
    g.damage_together(&hits);
    let dealt = history::permanents_dealt_damage_by(g.history(), item.object, before);
    g.end_sentence();
    instruction(g, |g| {
        for creature in dealt {
            exile_if_it_would_die(g, item, 0, creature);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(
        &[targets::CREATURE, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN],
        damage_three_creatures_exile_those_that_would_die,
    ),
    granted_replacements: &[CREATURE_EXILED_INSTEAD_OF_DYING.text("If a creature dealt damage this way would die this turn, exile it instead.")],
    ..oracle::SERPENTINE_SPIKE
};
