use cantrip_api::*;
use cantrip_mechanics::{fight, history, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature you control deals damage equal to its power to target creature you don't control. Create a number of 1/1 green
/// Elf Warrior creature tokens equal to the amount of excess damage dealt this way." (CR 120.3, 120.10, 608.2b): with either target
/// illegal no damage is dealt. The excess is what was really dealt above lethal damage once prevention, replacement, damage
/// already marked and deathtouch were applied, on whatever it was dealt to, both parts when some was redirected; with none there is no token.
fn bite_then_elves_equal_to_excess(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(creature), Some(victim)) = (targets::object(g, item, 0), targets::object(g, item, 1)) else { return Ok(()) };
    let before = g.history().head() as usize;
    fight::bite(g, creature, victim);
    let excess = history::excess_dealt_by(g.history(), creature, before);
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::ELF_WARRIOR, excess)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL], bite_then_elves_equal_to_excess),
    ..oracle::WINDSWIFT_SLICE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
