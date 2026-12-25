use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Target Shapeshifter" (CR 109.2, 205.3): any permanent with the subtype, anyone's, this creature too.
fn shapeshifter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let wanted = q.words(asker.source).subtype(Subtype::Shapeshifter);
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.chars(id).has_subtype(wanted))
}

/// "Target Shapeshifter becomes a copy of target creature until your next turn" (CR 707.2, 611.2a): the two targets may be the same
/// creature (CR 601.2c), and nothing happens unless both are still legal.
fn shapeshifter_becomes_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::first_target_becomes_a_copy_of_the_second(g, item, |copied| copied, Duration::UntilNextTurnOf(item.controller))
}

/// Changeling is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{U}"), shapeshifter_becomes_a_copy, "{2}{U}: Target Shapeshifter becomes a copy of target creature until your next turn.")
        .targets(&[target(shapeshifter), targets::CREATURE])],
    ..oracle::SHAPESHARER
};
