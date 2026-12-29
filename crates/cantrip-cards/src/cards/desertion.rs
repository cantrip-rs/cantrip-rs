use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Counter target spell. If an artifact or creature spell is countered this way, put that card onto the battlefield under your control
/// instead of into its owner's graveyard." (CR 701.6a, 614.1a, 614.6): what the spell is, is read on the stack, before it is countered.
/// The card is never in the graveyard. It is a new object that was not cast.
fn counter_and_keep_an_artifact_or_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let chars = g.chars(spell);
    if chars.is(CardType::Artifact) || chars.is(CardType::Creature) {
        return g.counter_onto_battlefield(spell, item.controller);
    }
    g.counter(spell);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], counter_and_keep_an_artifact_or_creature), ..oracle::DESERTION };
