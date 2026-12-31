use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target creature or planeswalker. Create two Blood tokens." Both Blood tokens are made together as one creation
/// (CR 111.10g, CR 701.7a), and only if the spell resolves: with its target gone it does not (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    tokens::create_by_rule(g, item.controller, &tokens::BLOOD, 2, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effect), ..oracle::GRISLY_RITUAL };

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
