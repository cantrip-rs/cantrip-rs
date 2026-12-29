use cantrip_api::*;
use cantrip_mechanics::{morph, triggers};
use cantrip_oracle as oracle;

/// "Add {G}{U}{R}" (CR 106.4): one mana of each of the three colors.
fn add_g_u_r(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::G, 1);
    g.add_mana(item.controller, Mana::U, 1);
    g.add_mana(item.controller, Mana::R, 1);
    Ok(())
}

/// Morph {2} (CR 702.37). "{T}: Add {G}, {U}, or {R}" is a mana ability (CR 605.1a); the trigger is
/// none, as turning a creature face up is no mana ability, so it uses the stack (CR 605.1b).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}")), "Morph {2}")],
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Green, Color::Blue, Color::Red]), "{T}: Add {G}, {U}, or {R}."),
        triggered(
            triggers::THIS_TURNED_FACE_UP,
            add_g_u_r,
            "When this creature is turned face up, add {G}{U}{R}.",
        )
        .produces_mana(),
    ],
    ..oracle::RATTLECLAW_MYSTIC
};
