use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create three 1/1 green Saproling creature tokens." (CR 111.1, 701.7a): all three as one event.
fn swarm(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SAPROLING, 3)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], swarm), ..oracle::SPORE_SWARM };

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
