use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target Elf" (CR 115.1, 205.3m): an Elf permanent of either player, creature or not, the word read through the Lodge's text
/// (CR 612.2).
fn elf(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Elf])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{G}, {T}"), effects::untap_targets, "{G}, {T}: Untap target Elf.").targets(&[target(elf)]),
    ],
    ..oracle::WIREWOOD_LODGE
};
