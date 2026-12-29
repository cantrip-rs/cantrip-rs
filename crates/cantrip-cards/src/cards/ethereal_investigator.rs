use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::{THIS_ENTERS, YOU_DRAW_YOUR_SECOND_CARD};
use cantrip_oracle as oracle;

/// "When this creature enters, investigate X times, where X is the number of opponents you have" (CR 701.16a, 603.6a): the
/// opponents still in the game are counted as the trigger resolves (CR 608.2h), one Clue for each investigation.
fn investigate_once_per_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = g.state().opponents(item.controller).count();
    for _ in 0..opponents {
        tokens::investigate(g, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            investigate_once_per_opponent,
            "When this creature enters, investigate X times, where X is the number of opponents you have. (To investigate, create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")",
        ),
        triggered(
            YOU_DRAW_YOUR_SECOND_CARD,
            tokens::create_a_white_flying_spirit,
            "Whenever you draw your second card each turn, create a 1/1 white Spirit creature token with flying.",
        ),
    ],
    ..oracle::ETHEREAL_INVESTIGATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE, &tokens::WHITE_FLYING_SPIRIT];
