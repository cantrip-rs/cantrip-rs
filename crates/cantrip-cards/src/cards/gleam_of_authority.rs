use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::statics::{grant_delayed_ability, have_vigilance};
use cantrip_mechanics::{bolster, targets};
use cantrip_oracle as oracle;

/// "+1/+1 for each +1/+1 counter on other creatures you control" (CR 613.4c): "you" is the Aura's controller (CR 109.5), whoever
/// controls the enchanted creature, and "other" leaves out the enchanted creature alone.
fn plus_one_for_each_counter_on_the_others(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let (you, enchanted) = (state.obj(source).controller, state.obj(source).attached_to);
    let n: i32 = state
        .battlefield()
        .iter()
        .filter(|&&id| Some(id) != enchanted && state.obj(id).controller == you && q.chars(id).is(CardType::Creature))
        .map(|&id| state.obj(id).counters(CounterKind::PlusOne) as i32)
        .sum();
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "Has vigilance and [the ability]" (CR 613.1f): one effect in one layer.
fn have_vigilance_and_the_ability(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_vigilance(q, source, chars);
    grant_delayed_ability(q, source, chars);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    // The enchanted creature's own ability: its controller bolsters.
    delayed: &[ability(cost("{W}").and(TAP), bolster::effect::<1>, "{W}, {T}: Bolster 1.")],
    statics: &[
        static_ability(
            Layer::PtModify,
            attached_object,
            plus_one_for_each_counter_on_the_others,
            "Enchanted creature gets +1/+1 for each +1/+1 counter on other creatures you control.",
        ),
        static_ability(Layer::Ability, attached_object, have_vigilance_and_the_ability, "Enchanted creature has vigilance and \"{W}, {T}: Bolster 1.\""),
    ],
    ..oracle::GLEAM_OF_AUTHORITY
};
