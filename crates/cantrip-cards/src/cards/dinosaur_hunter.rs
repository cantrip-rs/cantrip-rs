use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever this creature deals damage to a Dinosaur" (CR 603.2, 120.8): any damage, combat or not, dealt to a permanent that is a
/// Dinosaur, the word read through this card's own text (CR 612.2). The Dinosaur is the trigger's subject.
fn deals_damage_to_a_dinosaur(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Object(id), .. }
            if *from == source && q.chars(*id).has_subtype(q.words(source).subtype(Subtype::Dinosaur)) =>
        {
            Fired::about(Target::Object(*id))
        }
        _ => None,
    }
}

const DEALS_DAMAGE_TO_A_DINOSAUR: Trigger = when(EventMask::DAMAGE, deals_damage_to_a_dinosaur);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_DAMAGE_TO_A_DINOSAUR,
        effects::destroy_subject,
        "Whenever this creature deals damage to a Dinosaur, destroy that creature.",
    )],
    ..oracle::DINOSAUR_HUNTER
};
