use cantrip_api::*;
use cantrip_mechanics::haunt::{self, THIS_ENTERS_OR_THE_CREATURE_IT_HAUNTS_DIES};
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        haunt::trigger("Haunt (When this creature dies, exile it haunting target creature.)"),
        triggered(THIS_ENTERS_OR_THE_CREATURE_IT_HAUNTS_DIES, tokens::create_bats::<2>, "When this creature enters or the creature it haunts dies, create two 1/1 black Bat creature tokens with flying."),
    ],
    ..oracle::BELFRY_SPIRIT
};

pub static EXTRA: &[&CardDef] = &[&tokens::BAT];
