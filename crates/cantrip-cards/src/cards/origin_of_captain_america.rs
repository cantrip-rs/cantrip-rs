use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// I: "Put a +1/+1 counter on target creature you control. It gains first strike and vigilance until end of turn." (CR 122.1a,
/// 611.2a): the counter first, then both keywords as one instruction; nothing with the target illegal (CR 608.2b).
fn counter_first_strike_and_vigilance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, 1);
    g.end_sentence();
    let gained = Keywords::of(&[Keyword::FirstStrike, Keyword::Vigilance]);
    g.add_effect(item.object, creature, EffectKind::AddKeywords(gained), Duration::EndOfTurn);
    Ok(())
}

/// II: "Create a colorless Equipment artifact token named Sturdy Shield with 'Equipped creature gets +1/+2' and equip {2}." (CR
/// 111.1, 111.4): one Sturdy Shield, made unattached; it is not attached to anything as it enters.
fn create_sturdy_shield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::STURDY_SHIELD, 1).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, counter_first_strike_and_vigilance, "I \u{2014} Put a +1/+1 counter on target creature you control. It gains first strike and vigilance until end of turn.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        chapter(2, create_sturdy_shield, "II \u{2014} Create a colorless Equipment artifact token named Sturdy Shield with \"Equipped creature gets +1/+2\" and equip {2}."),
        chapter(3, effects::tap_and_stun::<1>, "III \u{2014} Tap up to one target creature and put a stun counter on it.")
            .targets(&[targets::CREATURE.optional()]),
    ],
    ..oracle::ORIGIN_OF_CAPTAIN_AMERICA
};

pub static EXTRA: &[&CardDef] = &[&tokens::STURDY_SHIELD];
