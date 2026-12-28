use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+1 for each other creature you control that shares a creature type with it." (CR 613.4c, layer
/// 7c; 205.3m): the creatures the Equipment's controller has, other than the equipped one, each counted once however many
/// creature types it shares with it (the types as the type-changing layers left them, a changeling having every one); a
/// creature with none shares none.
fn plus_one_per_other_creature_sharing_a_type(q: &dyn LayerQuery, source: ObjectId, creature: ObjectId, chars: &mut Chars) {
    let you = q.controller(source);
    let mine = q.chars(creature).subtypes;
    let n = q
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| {
            let other = q.chars(id);
            id != creature && q.controller(id) == you && other.is(CardType::Creature) && statics::shares_creature_type(mine, other.subtypes)
        })
        .count() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[static_ability_for_each(
        Layer::PtModify,
        attached_object,
        plus_one_per_other_creature_sharing_a_type,
        "Equipped creature gets +1/+1 for each other creature you control that shares a creature type with it.",
    )],
    ..oracle::STONEFORGE_MASTERWORK
};
