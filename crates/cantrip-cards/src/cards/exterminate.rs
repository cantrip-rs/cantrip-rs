use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "An untapped Dalek you control" (CR 205.3m, 612.2): the cost itself asks for an untapped permanent of the caster's.
fn dalek(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Dalek))
}

/// "If a replicate cost was paid for it" (CR 702.56a).
fn replicated(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).paid > 0
}

/// "Copy it for each time you paid its replicate cost. You may choose new targets for the copies." (CR 702.56a, 707.10c): each time took
/// one Dalek tapped, so the Daleks tapped are the times.
fn copy_for_each_payment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let times = g.history().spell_cost_objects(item.object, CostOrigin::Optional, CostPart(0)).count();
    g.copy_spell_times(item.object, item.controller, true, times as u32)?;
    Ok(())
}

/// "Destroy target creature. Its controller loses 3 life." (CR 701.8a, 119.3): its controller as it last was on the battlefield (CR
/// 608.2h), whether or not it was destroyed.
fn destroy_it_and_its_controller_loses_3(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    g.destroy(creature);
    g.end_sentence();
    g.lose_life(controller, 3);
    Ok(())
}

/// Replicate with a cost that is no mana (CR 702.56a): paying "tap an untapped Dalek you control" any number of times is tapping that
/// many of them, one optional cost that takes one or more.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], destroy_it_and_its_controller_loses_3),
    optional_cost: Some(OptionalCost::new(tap_one_or_more(dalek))),
    labels: &["Cast without replicating", "Replicate, tapping one or more Daleks"],
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        copy_for_each_payment,
        "Replicate\u{2014}Tap an untapped Dalek you control. (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)",
    )
    .condition(replicated)],
    ..oracle::EXTERMINATE
};
