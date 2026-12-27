use cantrip_api::*;
use cantrip_mechanics::triggers::{annihilator, CAST_THIS_SPELL};
use cantrip_mechanics::{devoid, haste_until_end_of_turn, targets, trample_until_end_of_turn};
use cantrip_oracle as oracle;

const FOR_EACH_OPPONENT: TargetSpec = targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.labelled("Creature {player} controls");

/// "When you cast this spell, for each opponent, gain control of up to one target creature that player controls until end of
/// turn. Untap those creatures. They gain trample, haste, and annihilator 1 until end of turn." (CR 613.1b, 611.2a, 608.2b,
/// 702.10, 702.19, 702.86): each target still legal is taken, all at once; the control and the untap are two sentences' effects
/// (CR 608.2c, 613.6), and the three granted abilities are given to each taken creature. With no target chosen for an opponent,
/// nothing is taken for that opponent.
fn take_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    g.gain_control_of_all(item.object, &creatures, item.controller, Duration::EndOfTurn);
    g.end_sentence();
    g.untap_together(&creatures);
    // The three granted abilities are one sentence's effects, each to every taken creature.
    let this = g.card_id(&CARD);
    instruction(g, |g| {
        for &creature in &creatures {
            trample_until_end_of_turn(g, item.object, creature);
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
            haste_until_end_of_turn(g, item.object, creature);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        triggered(
            CAST_THIS_SPELL,
            take_them,
            "When you cast this spell, for each opponent, gain control of up to one target creature that player controls until end of turn. Untap those creatures. They gain trample, haste, and annihilator 1 until end of turn.",
        )
        .targets(&[FOR_EACH_OPPONENT]),
        annihilator::<1>("Annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their choice.)"),
    ],
    // The granted annihilator 1 (the card's delayed ability 0).
    delayed: &[annihilator::<1>("Annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their choice.)")],
    ..oracle::HIDEOUS_TASKMASTER
};
