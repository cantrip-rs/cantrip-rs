use cantrip_api::*;
use cantrip_mechanics::{clash, effects, targets};
use cantrip_oracle as oracle;

const ON_TOP: Question = Question::new(
    "PutOnTopInstead",
    "put the creature on top of its owner's library?",
    "Otherwise it returns to its owner's hand",
    "On top",
    "To hand",
);

/// "Clash with an opponent, then return target creature to its owner's hand. If you win, you may put that creature on top of its
/// owner's library instead." (CR 701.30, 608.2d): where it goes is chosen after the clash, so an owner who kept a card on top has
/// the creature above it.
fn clash_and_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let won = clash::with_an_opponent(g, item)?.won;
    if won && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ON_TOP))? {
        g.put_into_library(&[creature], LibraryPlace::Top);
    } else {
        g.return_to_hand(&[creature]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], clash_and_return), ..oracle::WHIRLPOOL_WHELM };
