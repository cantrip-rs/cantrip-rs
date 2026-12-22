use cantrip_api::*;
use cantrip_mechanics::{choose_color, lands, targets};
use cantrip_oracle as oracle;

/// "{1}{W}: Target Merfolk you control gains protection from the color of your choice until end of turn." (CR 702.16a, 611.2a).
/// The color is chosen as the ability resolves (CR 608.2d), as Mother of Runes does; the Merfolk may be Sygg itself, since it is a
/// Merfolk (CR 205.3m). Islandwalk is the card data's keyword (CR 702.14).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(merfolk) = targets::object(g, item, 0) else { return Ok(()) };
    let color = choose_color(g, item.controller, item.object)?;
    g.add_effect(item.object, merfolk, EffectKind::Protection(ColorSet::of(color)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{W}"), effect, "{1}{W}: Target Merfolk you control gains protection from the color of your choice until end of turn.")
        .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>)])],
    ..oracle::SYGG_RIVER_GUIDE
};
