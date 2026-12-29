use cantrip_api::*;
use cantrip_mechanics::mana::enchanted_permanent_tapped_for_mana;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "... its controller adds an additional {G} for each Elf on the battlefield." (CR 605.1b, 605.4a, 205.3): one {G} for each
/// Elf permanent of any player, a Kindred one that is no creature too, counted as it resolves; "Elf" is read through the
/// Aura's words (CR 612.2).
fn adds_a_green_per_elf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(land) = item.subject else { return Ok(()) };
    let elf = g.words(item.object).subtype(Subtype::Elf);
    let elves = g.state().battlefield().iter().filter(|&&id| g.chars(id).has_subtype(elf)).count() as u32;
    g.add_mana(g.controller(land), Mana::G, elves);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    abilities: &[triggered(
        when(EventMask::TAPPED, enchanted_permanent_tapped_for_mana),
        adds_a_green_per_elf,
        "Whenever enchanted land is tapped for mana, its controller adds an additional {G} for each Elf on the battlefield.",
    )
    // No yield says an amount counted of one stated type: only the guess of what looks payable, which gates nothing, misses it (KI-192).
    .mana_ability(TriggeredMana::Unstated)],
    ..oracle::ELVISH_GUIDANCE
};
