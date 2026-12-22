use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::lands::count_you_control;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+1 for each creature you control" (CR 613.4c, layer 7c): "you" is the Equipment's controller
/// (CR 109.5), the creatures counted as the earlier layers made them, the other players' not among them.
fn plus_one_plus_one_per_creature_you_control(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let creatures = count_you_control(view, source, &|c| c.is(CardType::Creature));
    chars.power = chars.power.map(|v| v + creatures);
    chars.toughness = chars.toughness.map(|v| v + creatures);
}

/// The Adventure, Ysgard's Call: "Create X 1/1 white Soldier creature tokens." X is the value announced as it was cast (CR 107.3a).
fn create_x_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SOLDIER, item.x)?;
    Ok(())
}

pub static ADV: CardDef = CardDef {
    spell: spell(&[], create_x_soldiers),
    ..oracle::YSGARDS_CALL
};

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{3}"), "Equip {3}")],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_one_plus_one_per_creature_you_control, "Equipped creature gets +1/+1 for each creature you control.")],
    adventure: Some(&ADV),
    ..oracle::HORN_OF_VALHALLA
};

pub static EXTRA: &[&CardDef] = &[&ADV, &tokens::SOLDIER];
