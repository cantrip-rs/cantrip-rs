use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics::has_delayed_ability, targets, tokens};
use cantrip_oracle as oracle;

/// "Enchanted creature has '{T}: Create a 1/1 green Elf Warrior creature token.'" (CR 613.1f, 113.8): the ability is the
/// creature's, so its controller activates it and gets the token (the card's ruling), and {T} is that creature's.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[ability(TAP, tokens::create_an_elf_warrior, "{T}: Create a 1/1 green Elf Warrior creature token.")],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        has_delayed_ability::<0>,
        "Enchanted creature has \"{T}: Create a 1/1 green Elf Warrior creature token.\"",
    )],
    ..oracle::PRESENCE_OF_GOND
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
