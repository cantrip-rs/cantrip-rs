use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::{effects, select, statics, targets, triggers};
use cantrip_oracle as oracle;

fn sacrifice_when_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_sacrifice_when_you_do(g, item, select::artifact_or_creature_permanents(select::up_to(1)))
}

/// "Put a +1/+1 counter on that creature and each other creature you control that shares a creature type with it." (CR 122.1,
/// 205.3m): one each, however many types are shared, put on together. The creature types are the attacker's as this resolves,
/// or as it last was if it has left (CR 608.2h).
fn counters_on_it_and_its_kin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(attacker) = item.subject else { return Ok(()) };
    let types = g.chars(attacker).subtypes;
    let mut creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != attacker && g.chars(id).is(CardType::Creature) && statics::shares_creature_type(types, g.chars(id).subtypes))
        .collect();
    creatures.push(attacker);
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, 1);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_ATTACKS_SUBJECT,
            counters_on_it_and_its_kin,
            "Whenever equipped creature attacks, put a +1/+1 counter on that creature and each other creature you control that shares a creature type with it.",
        ),
        equip(mana("{1}"), "Equip {1}"),
    ],
    ..oracle::HOLY_FRAZZLE_CANNON
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        sacrifice_when_you_do,
        "When this Siege enters, you may sacrifice an artifact or creature. When you do, exile target artifact or creature an opponent controls.",
    )],
    delayed: &[delayed_trigger(effects::exile_first_target, "When you do, exile target artifact or creature an opponent controls.")
        .targets(&[targets::ARTIFACT_OR_CREATURE_AN_OPPONENT_CONTROLS])],
    back: Some(&BACK),
    ..oracle::INVASION_OF_NEW_CAPENNA
};
