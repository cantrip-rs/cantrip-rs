use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    delayed: &[ability(TAP.and(discard_cards(1)), |g, item| effects::draw(g, item, 1), "{T}, Discard a card: Draw a card.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "Sliver creatures you control have \"{T}, Discard a card: Draw a card.\"",
    )],
    ..oracle::HOLLOWHEAD_SLIVER
};
