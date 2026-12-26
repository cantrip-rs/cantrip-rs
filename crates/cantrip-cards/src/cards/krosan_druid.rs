use cantrip_api::*;
use cantrip_mechanics::kicker::was_kicked;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{4}{G}")),
    abilities: &[triggered(
        THIS_ENTERS,
        effects::gain_life_amount::<10>,
        "When this creature enters, if it was kicked, you gain 10 life.",
    )
    .condition(was_kicked)],
    ..oracle::KROSAN_DRUID
};
