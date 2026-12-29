use cantrip_api::*;
use cantrip_mechanics::{replicate, targets};
use cantrip_oracle as oracle;

/// "An untapped Dalek you control" (CR 205.3m, 612.2): the cost itself asks for an untapped permanent of the caster's.
fn dalek(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Dalek))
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

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], destroy_it_and_its_controller_loses_3),
    optional_cost: Some(replicate::by_tapping(dalek)),
    labels: &["Cast without replicating", "Replicate, tapping one or more Daleks"],
    abilities: &[replicate::trigger_by_tapping(
        "Replicate\u{2014}Tap an untapped Dalek you control. (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)",
    )],
    ..oracle::EXTERMINATE
};
