use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, untap each creature you control with a counter on it." (CR 122.1, 701.26b): a counter
/// of any kind (the ruling of 2023-10-13), on the creatures its controller controls as it resolves, untapped together.
fn untap_your_creatures_with_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.obj(id).has_counters())
        .collect();
    g.untap_together(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_CAST_A_SPELL_FROM_OUTSIDE_YOUR_HAND,
            effects::plus_one_counter_on_target,
            "Paradox \u{2014} Whenever you cast a spell from anywhere other than your hand, put a +1/+1 counter on target creature.",
        )
        .targets(&[targets::CREATURE]),
        triggered(
            triggers::YOUR_END_STEP,
            untap_your_creatures_with_a_counter,
            "Team TARDIS \u{2014} At the beginning of your end step, untap each creature you control with a counter on it.",
        ),
    ],
    ..oracle::THE_THIRTEENTH_DOCTOR
};
