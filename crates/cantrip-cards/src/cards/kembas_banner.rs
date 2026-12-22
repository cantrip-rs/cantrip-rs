use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::for_mirrodin;
use cantrip_mechanics::lands::count_you_control;
use cantrip_oracle as oracle;

/// "Equipped creature gets +1/+1 for each creature you control" (CR 613.4c, layer 7c): "you" is the controller of the
/// Equipment (CR 109.5), the creatures counted as the earlier layers left every permanent, the equipped creature among them.
fn plus_one_plus_one_per_creature_you_control(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let creatures = count_you_control(view, source, &|c| c.is(CardType::Creature));
    chars.power = chars.power.map(|v| v + creatures);
    chars.toughness = chars.toughness.map(|v| v + creatures);
}

pub static CARD: CardDef = CardDef {
    abilities: &[for_mirrodin::TRIGGER, equip(mana("{2}{W}"), "Equip {2}{W}")],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_one_plus_one_per_creature_you_control,
        "Equipped creature gets +1/+1 for each creature you control.",
    )],
    ..oracle::KEMBAS_BANNER
};

pub static EXTRA: &[&CardDef] = &[&for_mirrodin::REBEL];
