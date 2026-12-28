use cantrip_api::*;
use cantrip_mechanics::{library, tokens};
use cantrip_oracle as oracle;

// --- The token ----------------------------------------------------------------------------------------------------

/// The colorless snow artifact token named Icy Manalith with "{T}: Add one mana of any color." (CR 111.4, 205.4g).
pub static ICY_MANALITH: CardDef = CardDef {
    name: "Icy Manalith",
    has_cost: false,
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Artifact]),
    supertypes: Supertypes { basic: false, legendary: false, snow: true, world: false },
    abilities: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    text: "{T}: Add one mana of any color.",
    ..CardDef::BLANK
};

pub static EXTRA: &[&CardDef] = &[&ICY_MANALITH];

/// "{3}, {T}: Create a colorless snow artifact token named Icy Manalith with ..." (CR 701.7).
fn create_icy_manalith(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ICY_MANALITH, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{3}, {T}"),
            create_icy_manalith,
            "{3}, {T}: Create a colorless snow artifact token named Icy Manalith with \"{T}: Add one mana of any color.\"",
        ),
        ability(
            cost("{6}{R}{G}").and(TAP),
            library::look_at_top_cast_one_free_rest_to_bottom::<4>,
            "{6}{R}{G}, {T}: Look at the top four cards of your library. You may cast a spell from among them without paying its mana cost. Put the rest on the bottom of your library in a random order.",
        ),
    ],
    ..oracle::SVELLA_ICE_SHAPER
};
