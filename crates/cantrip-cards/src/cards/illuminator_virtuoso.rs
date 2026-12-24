use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever this creature becomes the target of a spell you control": a spell (not an ability) that this creature's
/// controller cast, targeting this creature as it is put on the stack (CR 115.1, 603.2).
fn targeted_by_a_spell_you_control(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), controller, ability: false, .. } if *t == me.source && *controller == me.controller => {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_TARGET, targeted_by_a_spell_you_control),
        effects::this_connives,
        "Whenever this creature becomes the target of a spell you control, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)",
    )],
    ..oracle::ILLUMINATOR_VIRTUOSO
};
