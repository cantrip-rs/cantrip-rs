use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target non-Vampire, non-Werewolf, non-Zombie creature." (CR 701.8, 205.3m, 115.1): a creature with any of those three
/// creature types is not a legal target; every other creature is.
fn creature_that_is_not_vampire_werewolf_or_zombie(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if {
            let chars = q.chars(id);
            let words = q.words(asker.source);
            !chars.has_subtype(words.subtype(Subtype::Vampire)) && !chars.has_subtype(words.subtype(Subtype::Werewolf)) && !chars.has_subtype(words.subtype(Subtype::Zombie))
        })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_that_is_not_vampire_werewolf_or_zombie)], effects::destroy_first_target),
    ..oracle::VICTIM_OF_NIGHT
};
