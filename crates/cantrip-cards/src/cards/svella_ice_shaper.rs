use cantrip_api::*;
use cantrip_mechanics::{choose, library, tokens, top_of_library};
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

/// "{6}{R}{G}, {T}: Look at the top four cards of your library. You may cast a spell from among them without paying its mana
/// cost. Put the rest on the bottom of your library in a random order." (CR 608.2g, 118.9). The cards are looked at,
/// one may be cast free (the most is one; a land is no spell, and a spell with X in its cost has X as zero, CR 107.3b), and the
/// rest go to the bottom after that cast is put on the stack, so before it resolves (the ruling).
fn look_at_top_four_cast_one_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 4);
    g.look_at(you, &looked);
    let terms = CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() };
    choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &looked, 1, terms, |_, _, _| true)?;
    library::rest_to_bottom_in_random_order(g, you, &looked);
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
            look_at_top_four_cast_one_free,
            "{6}{R}{G}, {T}: Look at the top four cards of your library. You may cast a spell from among them without paying its mana cost. Put the rest on the bottom of your library in a random order.",
        ),
    ],
    ..oracle::SVELLA_ICE_SHAPER
};
