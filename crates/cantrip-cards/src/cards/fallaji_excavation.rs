use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Create three tapped Powerstone tokens. You gain 3 life." (CR 111.10h) The three Powerstones are made together
/// as one creation, tapped; the life gain follows.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::POWERSTONE, 3, true)?;
    g.end_sentence();
    effects::gain_life(g, item, 3)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::FALLAJI_EXCAVATION };

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];
