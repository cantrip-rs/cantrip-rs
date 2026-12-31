use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Counter target creature or planeswalker spell. Create a Blood token." The Blood token is made only if the spell resolves:
/// with its target gone it does not (CR 608.2b).
fn counter_then_blood(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    g.end_sentence();
    tokens::create_blood(g, item.controller)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_OR_PLANESWALKER_SPELL], counter_then_blood), ..oracle::SYPHON_ESSENCE };

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
