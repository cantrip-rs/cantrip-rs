use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each Human you control" (CR 122.1, 608.2c): each Human its controller controls as the ability resolves,
/// counted then rather than when the attack trigger went on the stack.
fn a_counter_on_each_human(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_each_of_subtype_you_control(g, item, Subtype::Human, CounterKind::PlusOne, 1);
    Ok(())
}

/// "Humans you control gain indestructible until your next turn" (CR 611.2a, 702.12b): each Human its controller controls as the
/// spell resolves gets the keyword, and the effect ends when that player's next turn begins.
fn humans_gain_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let human = g.words(item.object).subtype(Subtype::Human);
    let humans: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(human)).collect();
    instruction(g, |g| {
        for human in humans {
            g.add_effect(item.object, human, EffectKind::AddKeywords(Keywords::of(&[Keyword::Indestructible])), Duration::UntilNextTurnOf(item.controller));
        }
    });
    Ok(())
}

/// The adventure face: Lupari Shield is a sorcery on the adventure side (CR 716.3); the card goes to exile as it resolves (CR 716.3d).
pub static LUPARI_SHIELD: CardDef = CardDef {
    spell: spell(&[], humans_gain_indestructible),
    ..oracle::LUPARI_SHIELD
};

/// Vigilance, trample and haste are the printed keywords. "Whenever Karvanista attacks" is the attack trigger (CR 603.2).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        a_counter_on_each_human,
        "Whenever Karvanista attacks, put a +1/+1 counter on each Human you control.",
    )],
    adventure: Some(&LUPARI_SHIELD),
    ..oracle::KARVANISTA_LOYAL_LUPARI
};

pub static EXTRA: &[&CardDef] = &[&LUPARI_SHIELD];
