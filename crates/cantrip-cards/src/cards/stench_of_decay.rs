use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Nonartifact creatures get -1/-1 until end of turn."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_creatures_where(g, item.object, |q, id| !q.chars(id).is(CardType::Artifact), -1, -1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::STENCH_OF_DECAY };
