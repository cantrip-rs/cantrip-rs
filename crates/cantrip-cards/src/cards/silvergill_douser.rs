use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -X/-0 until end of turn, where X is the number of Merfolk and/or Faeries you control." (CR 608.2h, 611.2a):
/// X is counted once, as the ability resolves, among the permanents its controller controls (CR 109.5), and is a fixed amount from
/// then on. A permanent that is both a Merfolk and a Faerie counts once. The subtypes are read through the card's words (CR 612.2).
/// With the target illegal the core does not resolve the ability (CR 608.2b).
fn shrink_power_by_merfolk_and_faeries(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let merfolk = g.words(item.object).subtype(Subtype::Merfolk);
    let faerie = g.words(item.object).subtype(Subtype::Faerie);
    let x = g.permanents_of(item.controller).into_iter().filter(|&id| {
        let chars = g.chars(id);
        chars.has_subtype(merfolk) || chars.has_subtype(faerie)
    }).count() as i32;
    pump(g, item.object, creature, -x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, shrink_power_by_merfolk_and_faeries, "{T}: Target creature gets -X/-0 until end of turn, where X is the number of Merfolk and/or Faeries you control.")
        .targets(&[targets::CREATURE])],
    ..oracle::SILVERGILL_DOUSER
};
