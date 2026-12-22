use cantrip_api::*;
use cantrip_mechanics::{effects, embalm};
use cantrip_oracle as oracle;

/// "When this creature becomes the target of a spell" (CR 115.1, 603.2): the creature became the target of a spell, whoever
/// controls it. An ability that targets it does not count (`ability` is false only for a spell, CR 113.3).
fn targeted_by_a_spell(_q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), ability: false, .. } if *t == source => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::BECAME_TARGET, targeted_by_a_spell),
            effects::sacrifice_self,
            "When this creature becomes the target of a spell, sacrifice it.",
        ),
        embalm::ability(
            mana("{3}{U}"),
            "Embalm {3}{U} ({3}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Illusion Warrior with no mana cost. Embalm only as a sorcery.)",
        ),
    ],
    ..oracle::LABYRINTH_GUARDIAN
};
