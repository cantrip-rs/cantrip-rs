use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell that targets a creature" (CR 603.2, 601.2c): a creature on the battlefield, under any player's
/// control, is among the spell's targets as it is cast.
fn you_cast_a_spell_that_targets_a_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_cast_a_spell_that_targets(q, me, event, |id| targets::permanent(q, id) && q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_spell_that_targets_a_creature),
        effects::plus_one_counter_on_this_and_scry::<1>,
        "Whenever you cast a spell that targets a creature, put a +1/+1 counter on Hawkeye. Scry 1.",
    )],
    ..oracle::HAWKEYE_BOWSLINGER
};
