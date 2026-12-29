use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{T}: Add {B}." (CR 605.1a) is a mana ability. The sacrifice ability draws and loses life, so it uses the stack (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        ability(
            cost("{1}{B}{B}, {T}").and(SACRIFICE_THIS),
            effects::draw_two_cards_and_lose_2_life,
            "{1}{B}{B}, {T}, Sacrifice this artifact: You draw two cards and lose 2 life.",
        ),
    ],
    ..oracle::INFERNAL_IDOL
};
