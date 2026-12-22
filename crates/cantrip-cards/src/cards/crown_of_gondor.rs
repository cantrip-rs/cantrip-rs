use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::lands::count_you_control;
use cantrip_mechanics::{effects, monarch, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+1 for each creature you control" (CR 613.4c, layer 7c): "you" is the Equipment's controller
/// (CR 109.5), whoever controls the creature, the creatures counted as the earlier layers made them.
fn plus_one_plus_one_per_creature_you_control(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let creatures = count_you_control(view, source, &|c| c.is(CardType::Creature));
    chars.power = chars.power.map(|v| v + creatures);
    chars.toughness = chars.toughness.map(|v| v + creatures);
}

/// "This ability costs {3} less to activate if you're the monarch" (CR 601.2f, 602.2b): the activating player is the
/// Equipment's controller, and only generic mana is reduced (CR 118.7a), so {4} becomes {1} and no lower.
fn less_three_if_you_are_the_monarch(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    if monarch::you_are_the_monarch(q, asker) { CostDelta::less(3) } else { CostDelta::less(0) }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::legendary_creature_you_control_enters),
            effects::become_monarch,
            "When a legendary creature you control enters, if there is no monarch, you become the monarch.",
        )
        .condition(monarch::there_is_no_monarch),
        equip(mana("{4}"), "Equip {4}. This ability costs {3} less to activate if you're the monarch.").cost_change(less_three_if_you_are_the_monarch),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_one_plus_one_per_creature_you_control, "Equipped creature gets +1/+1 for each creature you control.")],
    ..oracle::CROWN_OF_GONDOR
};
