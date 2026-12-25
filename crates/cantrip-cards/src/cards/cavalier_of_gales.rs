use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

/// "Shuffle it into its owner's library, then scry 2": the scry is made whether or not the card was still there to be shuffled in
/// (CR 608.2c), and is this ability's controller's, the library shuffled its owner's.
fn shuffle_it_in_then_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::put_what_this_became_into_library(g, item, LibraryPlace::ShuffledIn)?;
    effects::scry(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| effects::draw_then_put_two_back(g, item, 3),
            "When this creature enters, draw three cards, then put two cards from your hand on top of your library in any order.",
        ),
        triggered(triggers::THIS_DIES, shuffle_it_in_then_scry, "When this creature dies, shuffle it into its owner's library, then scry 2."),
    ],
    ..oracle::CAVALIER_OF_GALES
};
