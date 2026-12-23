use cantrip_api::*;
use cantrip_mechanics::players;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        players::each_opponent_sacrifices_a_permanent_unless_pays::<3>,
        "When this creature enters, each opponent sacrifices a permanent of their choice unless they pay {3}.",
    )],
    // "This creature can block only creatures with flying."
    keywords: Keywords::of(&[Keyword::Flying, Keyword::CanBlockOnlyCreaturesWithFlying]),
    ..oracle::RISHADAN_BRIGAND
};
