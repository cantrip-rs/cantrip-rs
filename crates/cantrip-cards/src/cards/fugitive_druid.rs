use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever this creature becomes the target of an Aura spell" (CR 603.2, 303.4a): a spell, not an ability of an Aura, whoever
/// casts it. The Aura word is one of `source`'s text (CR 612.1).
fn becomes_the_target_of_an_aura_spell(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(target), by, ability: false, .. }
            if *target == source && q.chars(*by).has_subtype(q.words(source).subtype(Subtype::Aura)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_TARGET, becomes_the_target_of_an_aura_spell),
        effects::draw_a_card,
        "Whenever this creature becomes the target of an Aura spell, you draw a card.",
    )],
    ..oracle::FUGITIVE_DRUID
};
