use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{T}: Add {B} or {G}." (CR 605.1a) is a mana ability. "{B/G}{B/G}{B/G}{B/G}, {T}, Sacrifice this artifact: Draw two cards." is not one:
/// it adds no mana, so it uses the stack (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Black, Color::Green]), "{T}: Add {B} or {G}."),
        ability(
            cost("{B/G}{B/G}{B/G}{B/G}, {T}").and(SACRIFICE_THIS),
            |g, item| effects::draw(g, item, 2),
            "{B/G}{B/G}{B/G}{B/G}, {T}, Sacrifice this artifact: Draw two cards.",
        ),
    ],
    ..oracle::GOLGARI_LOCKET
};
