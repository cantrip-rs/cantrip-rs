use cantrip_api::*;
use cantrip_mechanics::{effects, history, pump, targets, triggers};
use cantrip_oracle as oracle;

use super::undercity::CARD as UNDERCITY;

/// "Target attacking creature gains deathtouch until end of turn. If you've completed a dungeon, that creature also gets +5/+0 and
/// gains first strike and menace until end of turn" (CR 611.2a, 702.2, 702.7, 702.111): the creature is the ability's first
/// target, and nothing happens if it is no longer a legal target (CR 608.2b). Whether a dungeon is completed is read as the
/// ability resolves (CR 608.2c).
fn deathtouch_and_more_if_a_dungeon_is_completed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let completed = history::completed_a_dungeon(g, item.controller);
    effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Deathtouch);
    g.end_sentence();
    if completed {
        g.one_instruction(&mut |g| {
            pump(g, item.object, creature, 5, 0);
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::FirstStrike);
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Menace);
            Ok(())
        })?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::take_the_initiative, "When Rilsa Rael enters, you take the initiative."),
        triggered(
            triggers::YOU_ATTACK,
            deathtouch_and_more_if_a_dungeon_is_completed,
            "Whenever you attack, target attacking creature gains deathtouch until end of turn. If you've completed a dungeon, that creature also gets +5/+0 and gains first strike and menace until end of turn.",
        )
        .targets(&[targets::ATTACKING_CREATURE]),
    ],
    ..oracle::RILSA_RAEL_KINGPIN
};

pub static EXTRA: &[&CardDef] = &[&UNDERCITY];
