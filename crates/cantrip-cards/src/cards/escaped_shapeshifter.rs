use cantrip_api::*;
use cantrip_mechanics::{library, statics};
use cantrip_oracle as oracle;

/// "As long as an opponent controls a creature with flying not named Escaped Shapeshifter, this creature has flying. The same is true for
/// first strike, trample, and protection from any color" (CR 604.1, 613.1f, 702.16a): each of them on its own, from any creature of any
/// opponent, and each color of protection for itself. What such a creature has is asked again whenever characteristics are computed,
/// an ability another effect gave it among it (CR 613.8a).
fn has_what_an_opponents_creature_has(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = q.controller(source);
    for &id in q.state().battlefield() {
        if !q.state().opponents(you).any(|o| o == q.controller(id)) {
            continue;
        }
        let theirs = q.chars(id);
        if !theirs.is(CardType::Creature) || library::object_names_in_layers(q, id).contains(&"Escaped Shapeshifter") {
            continue;
        }
        for keyword in [Keyword::Flying, Keyword::FirstStrike, Keyword::Trample] {
            if theirs.has(keyword) {
                chars.keywords = chars.keywords.with(keyword);
            }
        }
        chars.protection = ColorSet(chars.protection.0 | theirs.protection_colors().0);
    }
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        has_what_an_opponents_creature_has,
        "As long as an opponent controls a creature with flying not named Escaped Shapeshifter, this creature has flying. The same is true for first strike, trample, and protection from any color.",
    )],
    ..oracle::ESCAPED_SHAPESHIFTER
};
