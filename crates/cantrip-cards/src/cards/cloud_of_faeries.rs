use cantrip_api::*;
use cantrip_mechanics::{triggers, untap};
use cantrip_oracle as oracle;

/// "When this creature enters, untap up to two lands." (CR 603.6a, 701.26b): the lands are chosen as the ability resolves,
/// not targeted (CR 115.10a), and any number up to two, including none, may be untapped.
fn untap_up_to_two_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    untap::up_to_lands(g, item.object, item.controller, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, untap_up_to_two_lands, "When this creature enters, untap up to two lands."),
        triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)"),
    ],
    ..oracle::CLOUD_OF_FAERIES
};
