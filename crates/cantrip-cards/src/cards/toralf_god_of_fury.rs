use cantrip_api::*;
use cantrip_mechanics::attach::{attached_creature_is_legendary, attached_object, equip};
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{has_delayed_ability, plus_pt};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "A creature or planeswalker an opponent controls is dealt excess noncombat damage" (CR 120.10): what `when_dealt_excess_damage`
/// leaves to the card.
fn noncombat_damage_to_an_opponents_creature_or_planeswalker(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    !dealt.combat
        && matches!(dealt.target, Target::Object(id)
            if (q.chars(id).is(CardType::Creature) || q.chars(id).is(CardType::Planeswalker))
                && q.state().opponents(me.controller).any(|p| p == q.controller(id)))
}

/// "Any target other than that permanent" (CR 115.4).
fn any_target_other_than_that_permanent(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != q.event_subject() && (targets::ANY.filter)(q, asker, t)
}

/// "It deals 3 damage to any target. Return Toralf's Hammer to its owner's hand." (CR 608.2c): the Hammer is the source of
/// the damage (the ruling), as it now is or last was (CR 113.7a); once it has changed zones it is a new object (CR 400.7) and
/// nothing is returned.
fn hammer_deals_3_damage_then_returns(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hammer = item.instance.granter;
    let target = g.state().target(item, 0);
    g.damage(hammer, target, 3);
    g.end_sentence();
    g.return_to_hand(&[hammer]);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    delayed: &[ability(
        cost("{1}{R}, {T}").and(UNATTACH_GIVER),
        hammer_deals_3_damage_then_returns,
        "{1}{R}, {T}, Unattach Toralf's Hammer: It deals 3 damage to any target. Return Toralf's Hammer to its owner's hand.",
    )
    .targets(&[targets::ANY])],
    statics: &[
        static_ability(
            Layer::Ability,
            attached_object,
            has_delayed_ability::<0>,
            "Equipped creature has \"{1}{R}, {T}, Unattach Toralf's Hammer: It deals 3 damage to any target. Return Toralf's Hammer to its owner's hand.\"",
        ),
        static_ability(Layer::PtModify, attached_creature_is_legendary, plus_pt::<3, 0>, "Equipped creature gets +3/+0 as long as it's legendary."),
    ],
    abilities: &[equip(mana("{1}{R}"), "Equip {1}{R}")],
    ..oracle::TORALFS_HAMMER
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_dealt_excess_damage(noncombat_damage_to_an_opponents_creature_or_planeswalker),
        effects::damage_first_target_that_much,
        "Whenever a creature or planeswalker an opponent controls is dealt excess noncombat damage, Toralf deals damage equal to the excess to any target other than that permanent.",
    )
    .targets(&[target(any_target_other_than_that_permanent)])],
    back: Some(&BACK),
    ..oracle::TORALF_GOD_OF_FURY
};
