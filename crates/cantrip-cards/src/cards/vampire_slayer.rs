use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever this creature deals damage to a Vampire" (CR 603.2, 120.8): any damage, combat or not, dealt to a permanent that is a
/// Vampire, the word read through this card's own text (CR 612.2). The Vampire is the trigger's subject.
fn deals_damage_to_a_vampire(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Object(id), .. }
            if *from == source && q.chars(*id).has_subtype(q.words(source).subtype(Subtype::Vampire)) =>
        {
            Fired::about(Target::Object(*id))
        }
        _ => None,
    }
}

const DEALS_DAMAGE_TO_A_VAMPIRE: Trigger = when(EventMask::DAMAGE, deals_damage_to_a_vampire);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_DAMAGE_TO_A_VAMPIRE,
        effects::destroy_subject,
        "Whenever this creature deals damage to a Vampire, destroy that creature.",
    )],
    ..oracle::VAMPIRE_SLAYER
};
