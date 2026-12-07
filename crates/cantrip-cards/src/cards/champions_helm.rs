use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::have_hexproof;
use cantrip_oracle as oracle;

/// "Equipped creature gets +2/+2" (layer 7c).
fn plus_two_plus_two(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.power = chars.power.map(|v| v + 2);
    chars.toughness = chars.toughness.map(|v| v + 2);
}

/// "As long as equipped creature is legendary" (CR 205.4, 613.1d) as `StaticDef::affects`: the creature this Equipment is
/// attached to, while its characteristics so far, as the earlier layers leave them (a legendary supertype granted in layer 4
/// counts), say it is legendary.
fn equipped_creature_that_is_legendary(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attached_object(view, source, affected, so_far) && so_far.supertypes.legendary
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{1}"), "Equip {1}")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_two_plus_two, "Equipped creature gets +2/+2."),
        static_ability(
            Layer::Ability,
            equipped_creature_that_is_legendary,
            have_hexproof,
            "As long as equipped creature is legendary, it has hexproof.",
        ),
    ],
    ..oracle::CHAMPIONS_HELM
};
