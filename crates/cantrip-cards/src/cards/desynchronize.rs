use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Target nonland permanent's owner puts it on their choice of the top or bottom of their library. Scry 2." (CR 108.3,
/// 701.22a): the owner, not the controller, chooses; then the caster scries two, a new sentence (CR 608.2c). With its only target
/// illegal the spell does nothing at all, so there is no scry then (CR 608.2b).
fn desynchronize(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    library::owner_puts_on_top_or_bottom(g, item.object, permanent)?;
    g.end_sentence();
    effects::scry_two(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::NONLAND_PERMANENT], desynchronize), ..oracle::DESYNCHRONIZE };
