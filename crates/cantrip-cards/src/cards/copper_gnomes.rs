use cantrip_api::*;
use cantrip_mechanics::hand;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}").and(SACRIFICE_THIS),
        hand::may_put_an_artifact_card_onto_battlefield,
        "{4}, Sacrifice this creature: You may put an artifact card from your hand onto the battlefield.",
    )],
    ..oracle::COPPER_GNOMES
};
