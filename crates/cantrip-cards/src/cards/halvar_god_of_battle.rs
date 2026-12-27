use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Creatures you control that are enchanted or equipped" (CR 303.4b, 301.5a): an Aura or an Equipment is attached to the
/// creature, whoever controls it (the ruling).
fn your_enchanted_or_equipped_creatures(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::enchanted_creatures_you_control(view, source, affected, so_far) || statics::equipped_creatures_you_control(view, source, affected, so_far)
}

/// "Target Aura or Equipment attached to a creature you control" (CR 115.1): whoever controls the Aura or Equipment.
fn aura_or_equipment_on_your_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    if !targets::permanent(q, id) {
        return false;
    }
    let words = q.words(asker.source);
    let it = q.chars(id);
    (it.has_subtype(words.subtype(Subtype::Aura)) || it.has_subtype(words.subtype(Subtype::Equipment)))
        && q.attached_to(id).is_some_and(|host| q.chars(host).is(CardType::Creature) && q.controller(host) == asker.controller)
}

/// "You may attach [it] to target creature you control." (CR 701.3a, 701.3b, 608.2b): nothing if either target is illegal
/// (the ruling), if it is attached there already or if it can't be attached to that creature; otherwise asked as this
/// resolves.
fn may_move_it_to_the_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(attachment), Some(creature)) = (targets::object(g, item, 0), targets::object(g, item, 1)) else { return Ok(()) };
    if g.attached_to(attachment) != Some(creature)
        && g.can_attach_to(attachment, creature)
        && effects::ask_may(g, item.controller, attachment, Purpose::Attach)?
    {
        g.attach(attachment, creature);
    }
    Ok(())
}

/// Sword of the Realms, the modal double-faced card's back face (CR 712.3). "Equipped creature gets +2/+0 and has
/// vigilance." is one effect in two layers (CR 613.6).
pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::ATTACHED_CREATURE_DIES_ABOUT_IT,
            effects::return_what_it_became_to_hand,
            "Whenever equipped creature dies, return it to its owner's hand.",
        ),
        equip(mana("{1}{W}"), "Equip {1}{W}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_vigilance, "Equipped creature has vigilance."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 0>, "Equipped creature gets +2/+0.").continues(),
    ],
    ..oracle::SWORD_OF_THE_REALMS
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_BEGINNING_OF_COMBAT,
        may_move_it_to_the_creature,
        "At the beginning of each combat, you may attach target Aura or Equipment attached to a creature you control to target creature you control.",
    )
    .targets(&[target(aura_or_equipment_on_your_creature), targets::CREATURE_YOU_CONTROL])],
    statics: &[static_ability(
        Layer::Ability,
        your_enchanted_or_equipped_creatures,
        statics::have_double_strike,
        "Creatures you control that are enchanted or equipped have double strike.",
    )],
    back: Some(&BACK),
    ..oracle::HALVAR_GOD_OF_BATTLE
};
