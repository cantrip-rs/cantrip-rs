use cantrip_api::*;
use cantrip_mechanics::{attach, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +0/+2 for each other creature you control" (CR 613.4c, 303.4): the creatures under the Aura's controller
/// other than the creature it enchants, as the earlier layers left them. "Other" is read as other than the enchanted creature.
fn plus_toughness_per_other_creature(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = view.state();
    let you = state.obj(source).controller;
    let enchanted = state.obj(source).attached_to;
    let n = state
        .battlefield()
        .iter()
        .filter(|&&id| Some(id) != enchanted && state.obj(id).controller == you && view.chars(id).is(CardType::Creature))
        .count() as i32;
    chars.toughness = chars.toughness.map(|v| v + 2 * n);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        plus_toughness_per_other_creature,
        "Enchanted creature gets +0/+2 for each other creature you control.",
    )],
    ..oracle::CONCLAVES_BLESSING
};
