use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "All nonland permanents" (CR 110.1, 613.1e): judged on the card types the earlier layers left. The enchantment itself is one of
/// them.
fn nonland_permanents(q: &dyn LayerQuery, _source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).zone.kind() == ZoneKind::Battlefield && !so_far.is(CardType::Land)
}

/// "All nonland permanents are the chosen color" (CR 105.3, 613.1e): the chosen color replaces the colors each has.
/// With no color chosen nothing changes (CR 607.5a).
fn becomes_the_chosen_color(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(color) = q.state().chosen_color(q.linked_to(source)) {
        chars.colors = ColorSet::of(color);
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_choosing_a_color),
    statics: &[static_ability(
        Layer::Color,
        nonland_permanents,
        becomes_the_chosen_color,
        "All nonland permanents are the chosen color.",
    )],
    ..oracle::SHIFTING_SKY
};
