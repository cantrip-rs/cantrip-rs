use cantrip_api::*;
use cantrip_mechanics::{effects, exile_this_then_return_it_transformed, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on target creature or Vehicle you control. It gains vigilance until end of turn." (CR 122.1a, 702.20, 608.2b): a
/// Vehicle that isn't a creature gets both, and the counter counts once it is crewed (CR 301.7).
fn counter_and_vigilance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_target(g, item)?;
    g.end_sentence();
    effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Vigilance]).0 }>(g, item)
}

const TEXT: &str = "I, II \u{2014} Put a +1/+1 counter on target creature or Vehicle you control. It gains vigilance until end of turn.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, counter_and_vigilance, TEXT).targets(&[targets::CREATURE_OR_VEHICLE_YOU_CONTROL]),
        chapter(2, counter_and_vigilance, TEXT).targets(&[targets::CREATURE_OR_VEHICLE_YOU_CONTROL]),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    ..oracle::TALES_OF_MASTER_SESHIRO
};
