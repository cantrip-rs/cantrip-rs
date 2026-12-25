use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

fn bigger_creatures_and_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_get::<1, 0>(g, item)?;
    g.end_sentence();
    effects::scry(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_CAST_A_SPELL,
            bigger_creatures_and_scry,
            "Whenever you cast a spell, creatures you control get +1/+0 until end of turn. Scry 1.",
        ),
        triggered(
            triggers::THIS_DIES,
            |g, item| library::may_put_what_this_became_into_library(g, item, LibraryPlace::FromTop(4)).map(drop),
            "When Gandalf dies, you may put it into its owner's library fifth from the top.",
        ),
    ],
    ..oracle::GANDALF_WHITE_RIDER
};
