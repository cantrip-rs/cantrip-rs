use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target Elf or Soldier creature" (CR 115.1, 205.3m): a creature on the battlefield, any player's, with either type, both read through the
/// words of this creature's text (CR 612.2).
fn elf_or_soldier_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Elf, Subtype::Soldier])
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::target_creature_gets::<2, 2>, "{T}: Target Elf or Soldier creature gets +2/+2 until end of turn.")
        .targets(&[target(elf_or_soldier_creature)])],
    ..oracle::GRASSLAND_CRUSADER
};
