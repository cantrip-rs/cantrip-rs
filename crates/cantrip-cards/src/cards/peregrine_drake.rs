use cantrip_api::*;
use cantrip_mechanics::{triggers, untap};
use cantrip_oracle as oracle;

/// "When this creature enters, untap up to five lands." (CR 701.26b): any lands, chosen as it resolves and not targeted (the
/// card's ruling), zero to five of them, whoever controls them.
fn untap_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    untap::up_to_lands(g, item.object, item.controller, 5)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, untap_lands, "When this creature enters, untap up to five lands.")],
    ..oracle::PEREGRINE_DRAKE
};
