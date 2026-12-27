use cantrip_api::*;
use cantrip_mechanics::{combat, effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Target creature gains deathtouch until end of turn and must be blocked this turn if able" (CR 702.2b, 509.1c): one
/// instruction with two effects on the one target.
fn deathtouch_and_must_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch]).0 }>(g, item)?;
        combat::target_creature_must_be_blocked_this_turn(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], deathtouch_and_must_be_blocked),
    ways: &[flashback::way(cost("{G}"), "Flashback {G}")],
    lasting_rules: &[combat::MUST_BE_BLOCKED_THIS_TURN],
    ..oracle::DEADLY_ALLURE
};
