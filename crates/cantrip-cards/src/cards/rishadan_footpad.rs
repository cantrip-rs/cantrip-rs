use cantrip_api::*;
use cantrip_mechanics::players;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        players::each_opponent_sacrifices_a_permanent_unless_pays::<2>,
        "When this creature enters, each opponent sacrifices a permanent of their choice unless they pay {2}.",
    )],
    ..oracle::RISHADAN_FOOTPAD
};
