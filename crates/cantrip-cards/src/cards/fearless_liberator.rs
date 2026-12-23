use cantrip_api::*;
use cantrip_mechanics::{boast, tokens};
use cantrip_oracle as oracle;

/// "Boast — {2}{R}: Create a 2/1 red Dwarf Berserker creature token." (Activate only if this creature attacked this turn and only
/// once each turn.) The timing is `boast::ability`.
pub static CARD: CardDef = CardDef {
    abilities: &[boast::ability(
        "Boast \u{2014} {2}{R}: Create a 2/1 red Dwarf Berserker creature token. (Activate only if this creature attacked this turn and only once each turn.)",
        cost("{2}{R}"),
        &[],
        tokens::create_dwarf_berserkers::<1>,
    )],
    ..oracle::FEARLESS_LIBERATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::DWARF_BERSERKER];
