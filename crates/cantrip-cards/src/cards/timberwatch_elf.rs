use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target creature gets +X/+X until end of turn, where X is the number of Elves on the battlefield" (CR 608.2h): every
/// player's Elves, a noncreature one too (CR 308.2), counted once as this resolves, Timberwatch Elf among them (the ruling);
/// "Elf" is read through this card's text (CR 612.2).
fn gets_x_for_the_elves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let elf = g.words(item.object).subtype(Subtype::Elf);
    let x = g.state().battlefield().iter().filter(|&&id| g.chars(id).has_subtype(elf)).count() as i32;
    g.add_effect(item.object, creature, EffectKind::Pump(x, x), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, gets_x_for_the_elves, "{T}: Target creature gets +X/+X until end of turn, where X is the number of Elves on the battlefield.")
        .targets(&[targets::CREATURE])],
    ..oracle::TIMBERWATCH_ELF
};
