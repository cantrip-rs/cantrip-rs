use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics::you_control_a, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -4/-0 until end of turn." (CR 613.4c), then "If you control a Wizard, draw a card." (CR 608.2c: the check is
/// made as the spell resolves). Nothing happens when the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<-4, 0>(g, item)?;
    g.end_sentence();
    if you_control_a::<{ lands::sub(Subtype::Wizard) }>(g, &g.item_asker(item, item.controller)) {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::STREAM_OF_UNCONSCIOUSNESS };
