use cantrip_api::*;
use cantrip_mechanics::{reinforce, tokens};
use cantrip_oracle as oracle;

/// "Create three 1/1 green Elf Warrior creature tokens." (CR 111.1, 701.7a): three `ELF_WARRIOR` under the controller of the
/// resolving spell.
fn create_three_elf_warriors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELF_WARRIOR, 3)?;
    Ok(())
}

/// "Reinforce 3—{3}{G} ({3}{G}, Discard this card: Put three +1/+1 counters on target creature.)" (CR 702.77a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_three_elf_warriors),
    abilities: &[reinforce::ability::<3>(
        mana("{3}{G}"),
        "Reinforce 3—{3}{G} ({3}{G}, Discard this card: Put three +1/+1 counters on target creature.)",
    )],
    ..oracle::HUNTING_TRIAD
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
