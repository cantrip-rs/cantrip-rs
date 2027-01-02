use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Create a tapped Vibranium token." (CR 111.10w, 110.5b)
fn create_a_tapped_vibranium(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::VIBRANIUM, 1, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{3}, {T}"),
            create_a_tapped_vibranium,
            "{3}, {T}: Create a tapped Vibranium token. (It's an artifact with indestructible and \"{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.\")",
        ),
        ability(cost("{6}, {T}"), |g, item| effects::draw(g, item, 1), "{6}, {T}: Draw a card."),
    ],
    ..oracle::THE_GREAT_MOUND
};

pub static EXTRA: &[&CardDef] = &[&tokens::VIBRANIUM];
