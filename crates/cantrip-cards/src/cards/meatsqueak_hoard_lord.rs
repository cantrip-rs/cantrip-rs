use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "+3/+3 for every seven Foods you control" (CR 613.4c): the Foods divided by seven, rounded down, both words read through the
/// text of the source (CR 612.2).
fn plus_three_for_every_seven_foods(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let food = q.words(source).subtype(Subtype::Food);
    let bonus = 3 * (lands::count_you_control(q, source, &|c| c.has_subtype(food)) / 7);
    chars.power = chars.power.map(|v| v + bonus);
    chars.toughness = chars.toughness.map(|v| v + bonus);
}

pub static CARD: CardDef = CardDef {
    // "For every seven Foods you control, Squirrels you control get +3/+3." (CR 613.4c, layer 7c): Squirrels of this one's controller, itself
    // among them.
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_creatures_of_subtype::<{ lands::sub(Subtype::Squirrel) }>,
        plus_three_for_every_seven_foods,
        "For every seven Foods you control, Squirrels you control get +3/+3.",
    )],
    // "Whenever another creature dies, create a Food token." (CR 700.4, 111.10b): the death of another creature, once each turn.
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_DIES,
        tokens::create_a_food_token,
        "Whenever another creature dies, create a Food token. This ability triggers only once each turn. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
    )
    .triggers_each_turn(1)],
    ..oracle::MEATSQUEAK_HOARD_LORD
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
