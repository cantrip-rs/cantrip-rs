use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 1/1 green Elf Warrior creature token for each Elf you control." (CR 111.1, 701.7a, 608.2h): the Elves are counted
/// once, as the spell resolves, only the caster's (a permanent that is an Elf as it is now, a changeling included); the tokens
/// are made together after the count, so none of them is counted. Elf is read through the words of this spell's text (CR 612).
fn create_an_elf_warrior_for_each_elf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let elf = g.words(item.object).subtype(Subtype::Elf);
    let count = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(elf)).count() as u32;
    tokens::create(g, item.controller, &tokens::ELF_WARRIOR, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_an_elf_warrior_for_each_elf), ..oracle::ELVEN_AMBUSH };

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
