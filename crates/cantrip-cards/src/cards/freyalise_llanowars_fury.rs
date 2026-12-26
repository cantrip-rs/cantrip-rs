use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// The 1/1 green Elf Druid creature token with "{T}: Add {G}." (CR 111.4): a mana ability (CR 605.1a).
pub static ELF_DRUID: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    text: "{T}: Add {G}.",
    ..token!(Elf Druid)
};

fn create_an_elf_druid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ELF_DRUID, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), create_an_elf_druid, "+2: Create a 1/1 green Elf Druid creature token with \"{T}: Add {G}.\""),
        ability(loyalty(-2), effects::destroy_first_target, "\u{2212}2: Destroy target artifact or enchantment.")
            .targets(&[targets::ARTIFACT_OR_ENCHANTMENT]),
        ability(loyalty(-6), effects::draw_a_card_for_each_green_creature_you_control, "\u{2212}6: Draw a card for each green creature you control."),
    ],
    ..oracle::FREYALISE_LLANOWARS_FURY
};

pub static EXTRA: &[&CardDef] = &[&ELF_DRUID];
