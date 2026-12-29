use cantrip_api::*;
use cantrip_mechanics::{kicker as kicked, statics, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target land becomes an Island for as long as this creature remains on the battlefield" (CR 305.7, 611.2b): the land type is
/// set, so it loses its other land types and the abilities of its rules text and has "{T}: Add {U}". A Shaper that has left the
/// battlefield before this resolves makes the duration end before it began, and the effect does nothing.
fn target_land_becomes_an_island(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let island = g.words(item.object).subtype(Subtype::Island);
    g.add_effect(item.object, land, EffectKind::SetLandType(island), Duration::WhileSourceOnBattlefield);
    Ok(())
}

/// "This creature gets +1/+1 as long as an opponent controls an Island." (CR 604.1, 613.4c): the subtype read through the words
/// of its text (CR 612.2).
fn while_opponent_controls_island(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let island = q.words(source).subtype(Subtype::Island);
    let you = q.controller(source);
    source == affected && q.state().battlefield().iter().any(|&id| q.controller(id) != you && q.chars(id).has_subtype(island))
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{1}")),
    abilities: &[triggered(
        THIS_ENTERS,
        target_land_becomes_an_island,
        "When this creature enters, if it was kicked, target land becomes an Island for as long as this creature remains on the battlefield.",
    )
    .targets(&[targets::LAND])
    .condition(kicked::was_kicked)],
    statics: &[static_ability(
        Layer::PtModify,
        while_opponent_controls_island,
        statics::plus_pt::<1, 1>,
        "This creature gets +1/+1 as long as an opponent controls an Island.",
    )],
    ..oracle::TIDE_SHAPER
};
