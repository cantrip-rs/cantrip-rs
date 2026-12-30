use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "{T}: Add {G} or {U}." (CR 605.1a, 106.1b): the mana ability each other Elf is given, the Elf itself its source (CR 113.7).
/// Thranduil is an Elf too, so the grant below leaves it out.
pub static CARD: CardDef = CardDef {
    delayed: &[mana_ability(TAP, add_one_of(&[Color::Green, Color::Blue]), "{T}: Add {G} or {U}.")],
    // "Other Elves you control have ..." (CR 613.1f, layer 6): not Thranduil itself, and not an opponent's Elf.
    statics: &[static_ability(
        Layer::Ability,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Elf) }>,
        statics::grant_delayed_ability,
        "Other Elves you control have \"{T}: Add {G} or {U}.\"",
    )],
    // "Landfall — Whenever a land you control enters, create a 1/1 green Elf creature token." (CR 603.2, 111.1): the shared
    // `tokens::create_an_elf`, which Down in the Valley's Saga and Thranduil, Sindarin Liege also use.
    abilities: &[triggered(
        triggers::LANDFALL,
        tokens::create_an_elf,
        "Landfall \u{2014} Whenever a land you control enters, create a 1/1 green Elf creature token.",
    )],
    ..oracle::THRANDUIL_THE_STRATEGIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF];
