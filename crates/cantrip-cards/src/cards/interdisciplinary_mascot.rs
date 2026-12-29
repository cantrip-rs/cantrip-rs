use cantrip_api::*;
use cantrip_mechanics::library::{Rest, look_at_top};
use cantrip_mechanics::{triggers, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Look at the top four cards of your library. Put one of them into your hand and the rest on the bottom of your library in a
/// random order" (CR 401.4): one, not fewer, as many as there are to take.
fn take_one_of_the_top_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top(g, item.controller, item.object, 4, (1, 1), false, |_| true, Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<3>("Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {3}.)"),
        triggered(
            THIS_ENTERS,
            take_one_of_the_top_four,
            "When this creature enters, look at the top four cards of your library. Put one of them into your hand and the rest on the bottom of your library in a random order.",
        ),
    ],
    ..oracle::INTERDISCIPLINARY_MASCOT
};
