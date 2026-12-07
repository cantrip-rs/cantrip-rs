use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 1/1 green Elf Warrior creature token for each Elf you control." (CR 111.1, 701.7a, 608.2h): the Elves are counted
/// once, as the spell resolves, only the caster's (a permanent that is an Elf as it is now, a changeling included); the tokens
/// are made together after the count, so none of them is counted. Elf is read through the words of this spell's text (CR 612).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| tokens::create_x_where_x_is_the_number_you_control(g, item, &tokens::ELF_WARRIOR, Subtype::Elf)),
    ..oracle::ELVISH_PROMENADE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
