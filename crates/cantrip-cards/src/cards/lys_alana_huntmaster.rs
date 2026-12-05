use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "CreateToken",
    "create a 1/1 green Elf Warrior token?",
    "A 1/1 green Elf Warrior creature token",
    "Create an Elf Warrior",
    "Don't",
);

/// "you may create a 1/1 green Elf Warrior creature token." (CR 603.5, 608.2d, 111.1, 701.7a): its controller chooses as it
/// resolves - before the Elf spell that triggered it (the 2016-06-08 ruling). The token's colour and types come from this
/// card's words (CR 612.4).
fn may_create_an_elf_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        tokens::create(g, item.controller, &tokens::ELF_WARRIOR, 1)?;
    }
    Ok(())
}

/// "Whenever you cast an Elf spell" (CR 603.2, 601.2i): any spell its controller casts that is an Elf on the stack - a kindred
/// Elf spell too - the type read through this card's words (CR 612).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::subtype_spell_you_cast::<{ lands::sub(Subtype::Elf) }>),
        may_create_an_elf_warrior,
        "Whenever you cast an Elf spell, you may create a 1/1 green Elf Warrior creature token.",
    )],
    ..oracle::LYS_ALANA_HUNTMASTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
