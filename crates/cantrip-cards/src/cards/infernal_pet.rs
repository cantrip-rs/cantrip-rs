use cantrip_api::*;
use cantrip_mechanics::{effects, flurry};
use cantrip_oracle as oracle;

/// "Whenever you cast your second spell each turn, put a +1/+1 counter on this creature and it gains flying until end of turn."
/// The second-spell trigger (CR 603.2) puts one counter on the Pet and gives it flying for the rest of the turn (CR 611.2a,
/// 702.9b). The spells its controller cast earlier in the turn count, the Pet itself among them; the Pet cast as the second spell
/// is not on the battlefield yet, so it does not trigger itself.
pub static CARD: CardDef = CardDef {
    abilities: &[flurry::trigger(
        "Whenever you cast your second spell each turn, put a +1/+1 counter on this creature and it gains flying until end of turn.",
        effects::plus_one_counters_on_this_that_gains_until_end_of_turn::<1, { Keywords::of(&[Keyword::Flying]).0 }>,
    )],
    ..oracle::INFERNAL_PET
};
