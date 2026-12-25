use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this artifact enters or is put into a graveyard from the battlefield" (CR 603.6a, 603.10a): one ability on both events,
/// the second looked back on as the artifact last existed, as Ichor Wellspring's draw is.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_DIES,
        tokens::create_a_construct_1_1,
        "When this artifact enters or is put into a graveyard from the battlefield, create a 1/1 colorless Construct artifact creature token.",
    )],
    ..oracle::NIMBLEWRIGHT_SCHEMATIC
};

pub static EXTRA: &[&CardDef] = &[&tokens::CONSTRUCT_1_1];
