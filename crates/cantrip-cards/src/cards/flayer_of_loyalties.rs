use cantrip_api::*;
use cantrip_mechanics::triggers::{annihilator, CAST_THIS_SPELL};
use cantrip_mechanics::{haste_until_end_of_turn, targets, trample_until_end_of_turn};
use cantrip_oracle as oracle;

/// "When you cast this spell, gain control of target creature until end of turn. Untap that creature. Until end of turn, it has
/// base power and toughness 10/10 and gains trample, annihilator 2, and haste." (CR 613.1b, 611.2a, 613.4b, 702.10, 702.19,
/// 702.86): the control and the untap are two sentences; the base power and toughness and the three abilities are one
/// instruction (CR 608.2c). The granted annihilator is the card's delayed ability 0. A target no longer legal, and nothing
/// happens (CR 608.2b).
fn steal_and_become_10_10(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::EndOfTurn);
    g.end_sentence();
    g.untap(creature);
    let this = g.card_id(&CARD);
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::SetPt(10, 10), Duration::EndOfTurn);
        trample_until_end_of_turn(g, item.object, creature);
        g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
        haste_until_end_of_turn(g, item.object, creature);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            CAST_THIS_SPELL,
            steal_and_become_10_10,
            "When you cast this spell, gain control of target creature until end of turn. Untap that creature. Until end of turn, it has base power and toughness 10/10 and gains trample, annihilator 2, and haste.",
        )
        .targets(&[targets::CREATURE]),
        annihilator::<2>("Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of their choice.)"),
    ],
    // The granted annihilator 2 (the card's delayed ability 0).
    delayed: &[annihilator::<2>("Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of their choice.)")],
    ..oracle::FLAYER_OF_LOYALTIES
};
