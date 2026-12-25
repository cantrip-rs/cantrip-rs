use cantrip_api::*;
use cantrip_mechanics::battle_cry;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS_OR_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        battle_cry::TRIGGER,
        triggered(THIS_ENTERS_OR_DIES, tokens::create_bats::<1>, "When this creature enters or dies, create a 1/1 black Bat creature token with flying."),
    ],
    ..oracle::SANGUINE_EVANGELIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::BAT];
