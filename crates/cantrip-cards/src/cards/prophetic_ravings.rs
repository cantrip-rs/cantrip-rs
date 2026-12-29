use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{grant_delayed_ability, have_haste};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Enchanted creature has haste and \"{T}, Discard a card: Draw a card.\"" (CR 613.1f, 702.10): both are given in layer 6 by one
/// effect. The ability is the creature's (CR 113.8), so its controller activates it; the {T} is that creature's, and haste lets
/// it be tapped the turn it arrives (CR 302.6). Gleam of Authority and Super Speed grant their keyword or ability the same way.
fn haste_and_the_ability(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_haste(q, source, chars);
    grant_delayed_ability(q, source, chars);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[ability(TAP.and(discard_cards(1)), |g, item| effects::draw(g, item, 1), "{T}, Discard a card: Draw a card.")],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        haste_and_the_ability,
        "Enchanted creature has haste and \"{T}, Discard a card: Draw a card.\"",
    )],
    ..oracle::PROPHETIC_RAVINGS
};
