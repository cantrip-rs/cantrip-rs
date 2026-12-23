use cantrip_api::*;
use cantrip_mechanics::{effects, hideaway, mana, triggers::{THIS_ENTERS, THIS_LEAVES}};
use cantrip_oracle as oracle;

fn hide_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hideaway(g, item, 4)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, hide_a_card, "Hideaway 4 (When this creature enters, look at the top four cards of your library, exile one face down, then put the rest on the bottom in a random order.)"),
        triggered(
            THIS_LEAVES,
            effects::return_exiled_to_hand,
            "When this creature leaves the battlefield, put the exiled card into its owner's hand.",
        ),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::WATCHER_FOR_TOMORROW
};
