use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        RETURN_THIS,
        effects::draw_then_discard::<3, 4>,
        "Return this enchantment to its owner's hand: Draw three cards, then discard four cards.",
    )],
    ..oracle::ATTUNEMENT
};
