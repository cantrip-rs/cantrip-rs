use cantrip_api::*;
use cantrip_mechanics::{effects, greatest_power, targets};
use cantrip_oracle as oracle;

/// "Target non-Mutant creature" (CR 115.1, 205.3m): the type read through this card's words (CR 612.2), and asked as the ability
/// is put on the stack and as it resolves (the ruling).
fn non_mutant_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id)
        && q.chars(id).is(CardType::Creature)
        && !q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Mutant)))
}

/// "Put a +1/+1 counter on target creature you control. It becomes a Mutant in addition to its other types." (CR 122.1,
/// 205.1b, 611.2a): the type has no duration.
fn counter_and_become_a_mutant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, 1);
    g.end_sentence();
    let mutant = g.words(item.object).subtype(Subtype::Mutant);
    g.add_effect(item.object, creature, EffectKind::AddSubtype(mutant), Duration::Indefinite);
    Ok(())
}

/// "Draw cards equal to the greatest power among Mutants you control" (CR 208.1, 608.2h): the Mutant creatures you control as
/// the ability resolves (the ruling); none, or none above 0, draws nothing (CR 107.1b).
fn draw_for_the_greatest_mutant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mutant = g.words(item.object).subtype(Subtype::Mutant);
    let greatest = greatest_power::among_creatures_you_control_where(g, item.controller, |c| c.has_subtype(mutant));
    g.draw(item.controller, u32::try_from(greatest).unwrap_or(0));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::gain_control_of_target_while_you_control_source, "I \u{2014} Gain control of target non-Mutant creature for as long as you control this Saga.")
            .targets(&[target(non_mutant_creature)]),
        chapter(2, counter_and_become_a_mutant, "II \u{2014} Put a +1/+1 counter on target creature you control. It becomes a Mutant in addition to its other types.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        chapter(3, draw_for_the_greatest_mutant, "III \u{2014} Draw cards equal to the greatest power among Mutants you control."),
    ],
    ..oracle::VAULT_87_FORCED_EVOLUTION
};
