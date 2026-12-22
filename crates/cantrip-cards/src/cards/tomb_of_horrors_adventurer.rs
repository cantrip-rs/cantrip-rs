use cantrip_api::*;
use cantrip_mechanics::{copy, effects, history, triggers};
use cantrip_oracle as oracle;

use super::undercity::CARD as UNDERCITY;

/// "Copy it. If you've completed a dungeon, copy that spell twice instead. You may choose new targets for the copies." (CR 707.10,
/// 608.2c): whether a dungeon was completed is read as the ability resolves.
fn copy_it_or_copy_it_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let times = if history::completed_a_dungeon(g, item.controller) { 2 } else { 1 };
    copy::copy_the_cast_spell_times(g, item, times)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::take_the_initiative, "When this creature enters, you take the initiative."),
        triggered(
            triggers::YOU_CAST_YOUR_SECOND_SPELL,
            copy_it_or_copy_it_twice,
            "Whenever you cast your second spell each turn, copy it. If you've completed a dungeon, copy that spell twice instead. You may choose new targets for the copies. (A copy of a permanent spell becomes a token.)",
        ),
    ],
    ..oracle::TOMB_OF_HORRORS_ADVENTURER
};

pub static EXTRA: &[&CardDef] = &[&UNDERCITY];
