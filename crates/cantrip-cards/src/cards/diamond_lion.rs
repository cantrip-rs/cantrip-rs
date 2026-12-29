use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP.and(DISCARD_HAND).and(SACRIFICE_THIS),
        add_any_color(3),
        "{T}, Discard your hand, Sacrifice this creature: Add three mana of any one color. Activate only as an instant.",
    )
    .only_as_an_instant()],
    ..oracle::DIAMOND_LION
};
