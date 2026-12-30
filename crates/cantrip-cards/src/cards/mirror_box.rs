use cantrip_api::*;
use cantrip_mechanics::{library, statics};
use cantrip_oracle as oracle;

/// "The 'legend rule' doesn't apply to permanents you control" (CR 704.5j, 604.1).
fn permanent_you_control(q: &dyn Query, me: &Asker, legend: ObjectId) -> bool {
    q.controller(legend) == me.controller
}

/// "Each legendary creature you control" (CR 205.4a, 613.4c), as the earlier layers made it.
fn your_legendary_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && so_far.supertypes.legendary
}

/// "Each nontoken creature you control".
fn your_nontoken_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && !q.state().obj(affected).token
}

/// "+1/+1 for each other creature you control with the same name as that creature" (CR 201.2a, 613.4c): a token counts; a
/// creature sharing any of its names counts once; a creature with no name shares none.
fn plus_one_for_each_other_of_the_name(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &mut Chars) {
    let names = library::object_names_in_layers(q, affected);
    let others = q
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| id != affected && q.controller(id) == q.controller(source) && q.chars(id).is(CardType::Creature))
        .filter(|&&id| library::object_names_in_layers(q, id).iter().any(|name| names.contains(name)))
        .count() as i32;
    chars.power = chars.power.map(|v| v + others);
    chars.toughness = chars.toughness.map(|v| v + others);
}

pub static CARD: CardDef = CardDef {
    legend_rule_exempt: &[permanent_you_control],
    statics: &[
        static_ability(Layer::PtModify, your_legendary_creatures, statics::plus_pt::<1, 1>, "Each legendary creature you control gets +1/+1."),
        static_ability_for_each(
            Layer::PtModify,
            your_nontoken_creatures,
            plus_one_for_each_other_of_the_name,
            "Each nontoken creature you control gets +1/+1 for each other creature you control with the same name as that creature.",
        ),
    ],
    ..oracle::MIRROR_BOX
};
