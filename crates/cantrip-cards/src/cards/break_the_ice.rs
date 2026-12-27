use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Snow or could produce {C}": the snow supertype (CR 205.4g), or a mana ability that could make colorless mana, whether or not
/// it could be activated now, so a tapped land counts (CR 106.7).
fn is_snow_or_could_produce_colorless(q: &dyn Query, land: ObjectId) -> bool {
    q.chars(land).supertypes.snow || q.producible_types(land).1
}

fn land_that_is_snow_or_could_produce_colorless(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::LAND.filter)(q, asker, t) && matches!(t, Target::Object(id) if is_snow_or_could_produce_colorless(q, id))
}

/// "Destroy target land that is snow or could produce {C}." Overloaded (CR 702.96a), destroy each such land, all at once.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands: Vec<ObjectId> = if item.way == WAY_OVERLOAD {
        let affected = |id: &ObjectId| g.chars(*id).is(CardType::Land) && is_snow_or_could_produce_colorless(g, *id);
        g.state().battlefield().iter().copied().filter(affected).collect()
    } else {
        targets::object(g, item, 0).into_iter().collect()
    };
    g.destroy_all(&lands);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(land_that_is_snow_or_could_produce_colorless)], effect),
    overload: Some(mana("{4}{B}{B}")),
    ..oracle::BREAK_THE_ICE
};
