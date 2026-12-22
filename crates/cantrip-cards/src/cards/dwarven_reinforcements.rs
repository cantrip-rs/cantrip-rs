use cantrip_api::*;
use cantrip_mechanics::{foretell, tokens};
use cantrip_oracle as oracle;

/// A 2/1 red Dwarf Berserker creature token (CR 111.4, 205.3m). Dwarven Reinforcements creates two of these.
pub static DWARF_BERSERKER: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(1),
    ..token!(Dwarf Berserker)
};

/// "Create two 2/1 red Dwarf Berserker creature tokens." (CR 111.1). Foretell {1}{R} (CR 702.143a).
fn create_two_dwarf_berserkers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &DWARF_BERSERKER, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_two_dwarf_berserkers),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{1}{R}")),
    ..oracle::DWARVEN_REINFORCEMENTS
};

pub static EXTRA: &[&CardDef] = &[&DWARF_BERSERKER];
