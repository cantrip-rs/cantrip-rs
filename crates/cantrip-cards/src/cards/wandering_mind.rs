use cantrip_api::*;
use cantrip_mechanics::look_for_noncreature_nonland;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Look at the top six cards of your library. You may reveal a noncreature, nonland card from among them and put it
/// into your hand. Put the rest on the bottom of your library in a random order."
fn look(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_for_noncreature_nonland(g, item.controller, item.object, 6)
}

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(THIS_ENTERS, look, "When this creature enters, look at the top six cards of your library. You may reveal a noncreature, nonland card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    ],
    ..oracle::WANDERING_MIND
};
