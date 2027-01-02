use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "{T}: Add {C}." is the land's colorless mana ability, and "{1}, {T}: Add one mana of any color." pays one generic mana to tap for any
/// color (CR 605.1a).
///
/// "{4}, {T}: Create a tapped Powerstone token." makes an artifact, not mana, so it is not a mana ability (CR 605.1a): it uses the stack.
/// The land taps itself as part of the cost and pays four other mana. The Powerstone is the token of CR 111.10h.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(cost("{1}").and(TAP), add_any_color(1), "{1}, {T}: Add one mana of any color."),
        ability(
            cost("{4}").and(TAP),
            |g, item| tokens::create_tapped_powerstone(g, item.controller),
            "{4}, {T}: Create a tapped Powerstone token.",
        ),
    ],
    ..oracle::HALL_OF_TAGSIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];
