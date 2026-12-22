use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_mechanics::{Animation, animate, targets};
use cantrip_oracle as oracle;

/// "You may put three +1/+1 counters on target land you control. If you do, that land becomes a 0/0 Elemental creature with haste that's
/// still a land" (CR 603.3d, 608.2c, 122.1, 613.1d, 613.1f): the land is the target as the trigger goes on the stack; whether to put the
/// counters is the controller's choice as it resolves. "If you do" asks only for that choice, not how many counters replacement
/// effects left (CR 118.11, 118.12). If counters can't be put on the land (Solemnity) the choice is impossible and isn't offered
/// (CR 118.3, 608.2d). It keeps its land types, and
/// the animation has no duration (CR 611.2a), so it stays a creature. Nothing is asked if the land is no longer a legal target (CR 608.2b).
fn may_put_counters_and_animate_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    if g.counters_banned(land, g.controller(land), CounterKind::PlusOne) {
        return Ok(());
    }
    if !ask_may(g, item.controller, item.object, Purpose::PutCounters(CounterKind::PlusOne, 3))? {
        return Ok(());
    }
    g.add_counters(land, CounterKind::PlusOne, 3);
    let animation = Animation {
        power: 0,
        toughness: 0,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &[g.words(item.object).subtype(Subtype::Elemental)],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Haste]),
        ability: None,
    };
    animate(g, item.object, land, &animation, Duration::Indefinite);
    Ok(())
}

/// Cyclone Sire: "When this creature dies, you may put three +1/+1 counters on target land you control. If you do, that land becomes a
/// 0/0 Elemental creature with haste that's still a land" (CR 603.10a). Flying is printed in its keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        may_put_counters_and_animate_land,
        "When this creature dies, you may put three +1/+1 counters on target land you control. If you do, that land becomes a 0/0 Elemental creature with haste that's still a land.",
    )
    .targets(&[targets::LAND_YOU_CONTROL])],
    ..oracle::CYCLONE_SIRE
};
