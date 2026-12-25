use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{T}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness.\"",
    )],
    delayed: &[ability(
        TAP.and(sacrifice(1, filters::creature)),
        effects::gain_life_equal_sacrificed_creatures_toughness,
        "{T}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness.",
    )],
    enchant: Some(targets::LAND),
    ..oracle::ANIMAL_BONEYARD
};
