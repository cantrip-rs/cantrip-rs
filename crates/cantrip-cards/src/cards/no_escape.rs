use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target creature or planeswalker spell" (CR 701.6a). "If that spell is countered this way, exile it instead of putting it
/// into its owner's graveyard" (CR 701.6a, 400.7). "Scry 1" (CR 701.22) is done even when the spell can't be countered; with its one target gone
/// this does not resolve (CR 608.2b), so there is no scry.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(spell) = targets::object(g, item, 0) {
        g.counter_to(spell, CounterTo::Exile);
    }
    g.end_sentence();
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_OR_PLANESWALKER_SPELL], effect), ..oracle::NO_ESCAPE };
