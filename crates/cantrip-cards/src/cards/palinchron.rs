use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, untap};
use cantrip_oracle as oracle;

/// "When this creature enters, untap up to seven lands." (CR 701.26b): the controller chooses up to seven lands as the trigger
/// resolves, not targeted (`untap::up_to_lands`).
fn untap_up_to_seven_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    untap::up_to_lands(g, item.object, item.controller, 7)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, untap_up_to_seven_lands, "When this creature enters, untap up to seven lands."),
        ability(cost("{2}{U}{U}"), effects::return_this_to_hand, "{2}{U}{U}: Return this creature to its owner's hand."),
    ],
    ..oracle::PALINCHRON
};
