use cantrip_api::*;
use cantrip_mechanics::{foretell, tokens};
use cantrip_oracle as oracle;

/// "Create two 2/1 red Dwarf Berserker creature tokens." (CR 111.1). Foretell {1}{R} (CR 702.143a).
fn create_two_dwarf_berserkers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::DWARF_BERSERKER, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_two_dwarf_berserkers),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{1}{R}")),
    ..oracle::DWARVEN_REINFORCEMENTS
};

pub static EXTRA: &[&CardDef] = &[&tokens::DWARF_BERSERKER];
