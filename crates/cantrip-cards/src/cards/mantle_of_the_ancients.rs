use cantrip_api::*;
use cantrip_mechanics::{attach::{attached_object, auras_and_equipment_attached_to}, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

fn aura_or_equipment_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Aura, Subtype::Equipment])
}

/// "Return any number of target Aura and/or Equipment cards from your graveyard to the battlefield attached to enchanted
/// creature." (CR 608.2b, 608.2h, 303.4i, 301.5e): the creature is the one this Aura enchants as the ability resolves, or, if
/// this Aura has left, the last one it enchanted (the ruling, 2021-07-23), which may itself have gone: read raw from the Aura's
/// own row. They all enter together. An Aura that can't enchant it stays in the graveyard (CR 303.4i); an Equipment that can't
/// equip it enters unattached (CR 301.5e, with Unfinished Business's ruling of 2023-09-01 on the same words; this card's of
/// 2021-07-23, that such an Equipment stays, is older than that rule).
fn return_attached(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // An Aura attached to nothing has left by now (CR 704.5m): its old self is no legal host for anything.
    let host = g.obj(item.object).attached_to.unwrap_or(item.object);
    let entering: Vec<(ObjectId, PlayerId, ObjectId)> = targets::legal_objects(g, item).into_iter().map(|card| (card, item.controller, host)).collect();
    g.put_all_onto_battlefield_attached(&entering)?;
    Ok(())
}

/// "Enchanted creature gets +1/+1 for each Aura and Equipment attached to it." (CR 613.4c): whoever controls them, this
/// Aura among them.
fn plus_one_for_each_attached(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let Some(host) = q.state().obj(source).attached_to else { return };
    let bonus = auras_and_equipment_attached_to(q, host) as i32;
    chars.power = chars.power.map(|v| v + bonus);
    chars.toughness = chars.toughness.map(|v| v + bonus);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[triggered(
        THIS_ENTERS,
        return_attached,
        "When this Aura enters, return any number of target Aura and/or Equipment cards from your graveyard to the battlefield attached to enchanted creature.",
    )
    .targets(&[target(aura_or_equipment_card).between(0, TargetSpec::ANY_NUMBER)])],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_one_for_each_attached,
        "Enchanted creature gets +1/+1 for each Aura and Equipment attached to it.",
    )],
    ..oracle::MANTLE_OF_THE_ANCIENTS
};
