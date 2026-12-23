use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Gets -2/-2. It gets -5/-5 instead as long as you've completed a dungeon" (CR 613.4c, 611.3a).
fn gets_minus_two_or_five(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let change = if statics::you_have_completed_a_dungeon(q, source) { statics::plus_pt::<-5, -5> } else { statics::plus_pt::<-2, -2> };
    change(q, source, chars);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(triggers::THIS_ENTERS, effects::venture_into_the_dungeon, "When this Aura enters, venture into the dungeon.")],
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        gets_minus_two_or_five,
        "Enchanted creature gets -2/-2. It gets -5/-5 instead as long as you've completed a dungeon.",
    )],
    ..oracle::PRECIPITOUS_DROP
};
