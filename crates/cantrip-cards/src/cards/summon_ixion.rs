use cantrip_api::*;
use cantrip_mechanics::{effects, exile_target_until_leaves_effect, targets};
use cantrip_oracle as oracle;

const TWO_AND_THREE: &str = "II, III \u{2014} Put a +1/+1 counter on each of up to two target creatures you control. You gain 2 life.";

/// II, III: "Put a +1/+1 counter on each of up to two target creatures you control. You gain 2 life." With targets all illegal
/// the ability doesn't resolve (CR 608.2b); with none chosen the life is still gained.
fn counters_and_two_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_each_target(g, item)?;
    g.end_sentence();
    effects::gain_life(g, item, 2)
}

/// First strike is a core keyword. Chapter I (CR 610.3) exiles until this Saga leaves the battlefield, and not at all if it
/// has already left (CR 610.3b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, exile_target_until_leaves_effect, "I \u{2014} Aerospark \u{2014} Exile target creature an opponent controls until this Saga leaves the battlefield.")
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        chapter(2, counters_and_two_life, TWO_AND_THREE).targets(&[targets::CREATURE_YOU_CONTROL.between(0, 2)]),
        chapter(3, counters_and_two_life, TWO_AND_THREE).targets(&[targets::CREATURE_YOU_CONTROL.between(0, 2)]),
    ],
    ..oracle::SUMMON_IXION
};
