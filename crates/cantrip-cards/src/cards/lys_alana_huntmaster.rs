use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an Elf spell" (CR 603.2, 601.2i): any spell its controller casts that is an Elf on the stack - a kindred
/// Elf spell too - the type read through this card's words (CR 612). It
/// resolves before that spell (the 2016-06-08 ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::subtype_spell_you_cast::<{ lands::sub(Subtype::Elf) }>),
        tokens::may_create_an_elf_warrior,
        "Whenever you cast an Elf spell, you may create a 1/1 green Elf Warrior creature token.",
    )],
    ..oracle::LYS_ALANA_HUNTMASTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
