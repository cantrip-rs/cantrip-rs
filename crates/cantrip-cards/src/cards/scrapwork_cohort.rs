use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_ENTERS, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_a_soldier_artifact, "When this creature enters, create a 1/1 colorless Soldier artifact creature token."),
        unearth::ability(mana("{2}{W}"), "Unearth {2}{W}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::SCRAPWORK_COHORT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_ARTIFACT];
