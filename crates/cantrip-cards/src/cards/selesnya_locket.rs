use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{T}: Add {G} or {W}." (CR 605.1a) is a mana ability. "{G/W}{G/W}{G/W}{G/W}, {T}, Sacrifice this artifact: Draw two cards." is not one:
/// it adds no mana, so it uses the stack (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Green, Color::White]), "{T}: Add {G} or {W}."),
        ability(
            cost("{G/W}{G/W}{G/W}{G/W}, {T}").and(SACRIFICE_THIS),
            |g, item| effects::draw(g, item, 2),
            "{G/W}{G/W}{G/W}{G/W}, {T}, Sacrifice this artifact: Draw two cards.",
        ),
    ],
    ..oracle::SELESNYA_LOCKET
};
