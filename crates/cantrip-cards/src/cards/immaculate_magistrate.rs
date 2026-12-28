use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature for each Elf you control" (CR 608.2h): the Elf permanents are counted as the ability
/// resolves, "Elf" read through this card's words (CR 612.2).
fn counter_for_each_elf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let elf = g.words(item.object).subtype(Subtype::Elf);
    let elves = permanents_with_subtype_you_control(g, item.controller, elf);
    g.add_counters(creature, CounterKind::PlusOne, elves as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, counter_for_each_elf, "{T}: Put a +1/+1 counter on target creature for each Elf you control.")
        .targets(&[targets::CREATURE])],
    ..oracle::IMMACULATE_MAGISTRATE
};
