use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "When enchanted permanent leaves the battlefield, if it was historic" (CR 603.4, 603.6c, 603.10a, 700.6): looked back on,
/// so the permanent is judged as it last existed and the Aura may leave with it; whichever zone it goes to.
fn enchanted_historic_permanent_leaves(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. }
            if from.is(ZoneKind::Battlefield) && q.obj(source).attached_to == Some(*old) && triggers::is_historic(q, *old) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PERMANENT),
    statics: &[static_ability(Layer::Ability, attached_object, statics::have_hexproof, "Enchanted permanent has hexproof.")],
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, enchanted_historic_permanent_leaves),
        |g, item| effects::draw(g, item, 2),
        "When enchanted permanent leaves the battlefield, if it was historic, draw two cards.",
    )],
    ..oracle::CURATORS_WARD
};
