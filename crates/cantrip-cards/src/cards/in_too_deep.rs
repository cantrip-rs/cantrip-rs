use cantrip_api::*;
use cantrip_mechanics::{effects, attach::attached_object, lands, statics::{artifact_of_subtype_alone, colorless, grant_delayed_ability}, targets};
use cantrip_oracle as oracle;

const ENCHANTED: &str = "Enchanted permanent is a colorless Clue artifact with \"{2}, Sacrifice this artifact: Draw a card\" and loses all other abilities. (It's no longer a creature or planeswalker.)";

/// "Enchant creature, planeswalker, or Clue" (CR 303.4a, 205.3g): a creature, a planeswalker, or a permanent with
/// the artifact type Clue as the word is on this card's text now (CR 612.2).
fn creature_planeswalker_or_clue(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id)
        && (q.chars(id).is(CardType::Creature)
            || q.chars(id).is(CardType::Planeswalker)
            || q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Clue))))
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::SplitSecond]),
    enchant: Some(target(creature_planeswalker_or_clue)),
    statics: &[
        static_ability(Layer::Type, attached_object, artifact_of_subtype_alone::<{ lands::sub(Subtype::Clue) }>, ENCHANTED),
        static_ability(Layer::Color, attached_object, colorless, ENCHANTED).continues(),
        loses_all_abilities(attached_object, ENCHANTED).continues(),
        // "... with '{2}, Sacrifice this artifact: Draw a card'" (CR 613.1f): given after it lost the rest, so it keeps this one.
        static_ability(Layer::Ability, attached_object, grant_delayed_ability, ENCHANTED),
    ],
    delayed: &[ability(cost("{2}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{2}, Sacrifice this artifact: Draw a card")],
    ..oracle::IN_TOO_DEEP
};
