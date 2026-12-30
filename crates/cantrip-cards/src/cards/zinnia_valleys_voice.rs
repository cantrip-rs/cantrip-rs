use cantrip_api::*;
use cantrip_mechanics::{offspring, statics};
use cantrip_oracle as oracle;

/// "Zinnia gets +X/+0, where X is the number of other creatures you control with base power 1" (CR 613.4c, layer 7c; 208.4b): the
/// base power as what defines or sets it made it (layers 7a and 7b), whatever counters and other modifiers do to it.
fn plus_one_power_per_other_creature_with_base_power_one(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = view.state();
    let you = state.obj(source).controller;
    let counts = |id: ObjectId| {
        let other = view.chars(id);
        id != source && state.obj(id).controller == you && other.is(CardType::Creature) && other.base_power == Some(1)
    };
    let x = state.battlefield().iter().filter(|&&id| counts(id)).count() as i32;
    chars.power = chars.power.map(|power| power + x);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        plus_one_power_per_other_creature_with_base_power_one,
        "Zinnia gets +X/+0, where X is the number of other creatures you control with base power 1.",
    )],
    spell_gains: &[SpellGain { gains: statics::creature_spells_you_cast, ability: 0 }],
    labels: &["Cast without offspring", "Offspring {2}: pay an additional {2}"],
    delayed: &[offspring::granted(
        mana("{2}"),
        "Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)",
    )],
    ..oracle::ZINNIA_VALLEYS_VOICE
};
