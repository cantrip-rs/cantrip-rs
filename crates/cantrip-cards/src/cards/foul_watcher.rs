use cantrip_api::*;
use cantrip_mechanics::statics::{itself_with_delirium, plus_pt};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "When this creature enters, surveil 1" (CR 701.25a): the top card is looked at, and may go to the graveyard.
fn surveil_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::surveil(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        surveil_one,
        "When this creature enters, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        itself_with_delirium,
        plus_pt::<1, 0>,
        "Delirium \u{2014} This creature gets +1/+0 as long as there are four or more card types among cards in your graveyard.",
    )],
    ..oracle::FOUL_WATCHER
};
