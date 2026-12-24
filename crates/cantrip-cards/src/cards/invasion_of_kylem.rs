use cantrip_api::*;
use cantrip_mechanics::{effects, pump, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Up to two target creatures each get +2/+0 and gain vigilance and haste until end of turn." (CR 611.2a, 611.2c): one
/// instruction for every target that is still legal (CR 608.2b).
fn pump_and_gain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    instruction(g, |g| {
        for &creature in &creatures {
            pump(g, item.object, creature, 2, 0);
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Vigilance);
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Haste);
        }
    });
    Ok(())
}

/// "Whenever this token and at least one other creature token attack" (CR 508.1m, 603.2c): attackers declared together, the
/// others whatever they are called and whatever they attack.
fn this_and_another_creature_token_attack(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::AttackersDeclared { .. } = event else { return None };
    let mut attackers = q.state().attackers.iter().map(|a| a.id);
    if q.is_attacking(me.source) && attackers.any(|id| id != me.source && q.obj(id).token && q.chars(id).is(CardType::Creature)) {
        Fired::PLAIN
    } else {
        None
    }
}

/// The 3/2 red and white Warrior creature token (CR 111.4) with its own attack trigger.
pub static WARRIOR: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Red).0 | ColorSet::of(Color::White).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(2),
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, this_and_another_creature_token_attack),
        effects::plus_one_counter_on_this,
        "Whenever this token and at least one other creature token attack, put a +1/+1 counter on this token.",
    )],
    text: "Whenever this token and at least one other creature token attack, put a +1/+1 counter on this token.",
    ..token!(Warrior)
};

pub static BACK: CardDef = CardDef { spell: spell(&[], |g, item| tokens::create(g, item.controller, &WARRIOR, 2).map(|_| ())), ..oracle::VALORS_REACH_TAG_TEAM };

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        pump_and_gain,
        "When this Siege enters, up to two target creatures each get +2/+0 and gain vigilance and haste until end of turn.",
    )
    .targets(&[targets::CREATURE.between(0, 2)])],
    back: Some(&BACK),
    ..oracle::INVASION_OF_KYLEM
};

pub static EXTRA: &[&CardDef] = &[&WARRIOR];
