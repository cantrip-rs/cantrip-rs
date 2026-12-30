use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever a source deals damage to this creature, that source's controller mills that many cards." (CR 120.2, 701.17a,
/// 603.2): the damage dealt is the amount the trigger carries (`matched_damage_amount`), and the source's controller mills it.
fn that_sources_controller_mills_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(source) = item.subject.object() else { return Ok(()) };
    let controller = g.controller(source);
    g.mill(controller, item.matched_damage_amount());
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::A_SOURCE_DEALS_DAMAGE_TO_THIS,
        that_sources_controller_mills_that_many,
        "Whenever a source deals damage to this creature, that source's controller mills that many cards.",
    )
    .damage_amount()],
    ..oracle::BELLTOWER_SPHINX
};
