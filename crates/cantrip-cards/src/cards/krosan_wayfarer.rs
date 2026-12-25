use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::may_put_a_land_from_hand,
        "Sacrifice this creature: You may put a land card from your hand onto the battlefield.",
    )],
    ..oracle::KROSAN_WAYFARER
};
