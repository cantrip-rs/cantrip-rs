use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS_OR_DIES};
use cantrip_oracle as oracle;

/// "When this artifact enters or is put into a graveyard from the battlefield, draw a card" (CR 603.2, 603.6a, 603.10a):
/// one triggered ability that fires on either event, the second looked back on as the artifact last existed, so it
/// triggers even while the ability that triggered on its entering is still on the stack (the 2011-06-01 ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS_OR_DIES,
        |g, item| effects::draw(g, item, 1),
        "When this artifact enters or is put into a graveyard from the battlefield, draw a card.",
    )],
    ..oracle::ICHOR_WELLSPRING
};
