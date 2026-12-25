use cantrip_api::*;
use cantrip_mechanics::hand;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}, {T}"),
        hand::may_put_a_creature_card_onto_battlefield,
        "{G}, {T}: You may put a creature card from your hand onto the battlefield.",
    )],
    ..oracle::ELVISH_PIPER
};
