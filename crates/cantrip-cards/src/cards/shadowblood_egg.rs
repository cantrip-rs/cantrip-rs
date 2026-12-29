use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "{2}, {T}, Sacrifice this artifact: Add {B}{R}. Draw a card. (Activate only as an instant.)" is a mana ability (CR 605.1a):
/// it uses no stack, yet `only_as_an_instant` keeps it from being activated while a spell or ability is being paid for (CR 602.5e).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        cost("{2}, {T}").and(SACRIFICE_THIS),
        add_by(mana::add_two_and_draw::<{ Mana::B as u8 }, { Mana::R as u8 }>),
        "{2}, {T}, Sacrifice this artifact: Add {B}{R}. Draw a card. (Activate only as an instant.)",
    )
    .only_as_an_instant()],
    ..oracle::SHADOWBLOOD_EGG
};
