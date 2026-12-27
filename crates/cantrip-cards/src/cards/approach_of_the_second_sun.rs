use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_hand, effects};
use cantrip_oracle as oracle;

/// "You've cast another spell named Approach of the Second Sun this game" (CR 601.2i, 201.2): any earlier cast of the
/// controller's whose spell had that name as it was cast, whatever became of it (countered, or resolved), from wherever. This
/// spell's own cast is not another; a copy was never cast (CR 707.10), and the same card cast again is another spell (CR
/// 400.7).
fn cast_an_earlier_one(q: &dyn Query, you: PlayerId, this: ObjectId) -> bool {
    q.history()
        .select(EventQuery::kind(EventMask::CAST).player(you))
        .any(|r| matches!(r.event, Event::Cast(cast) if cast.spell != this && cast.chars(q).name == oracle::APPROACH_OF_THE_SECOND_SUN.name))
}

/// "If this spell was cast from your hand and you've cast another spell named Approach of the Second Sun this game, you win the
/// game. Otherwise, put Approach of the Second Sun into its owner's library seventh from the top and you gain 7 life." (CR
/// 104.2b, 608.2c): a copy was not cast from a hand, so it takes the second branch. A library of fewer than six cards takes it
/// on the bottom.
fn approach(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if cast_from_your_hand(g, item.object, item.controller) && cast_an_earlier_one(g, item.controller, item.object) {
        g.win_game(item.controller);
        return Ok(());
    }
    g.put_into_library(&[item.object], LibraryPlace::FromTop(6));
    effects::gain_life(g, item, 7)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], approach), ..oracle::APPROACH_OF_THE_SECOND_SUN };
