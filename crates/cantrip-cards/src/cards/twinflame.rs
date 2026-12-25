use cantrip_api::*;
use cantrip_mechanics::{delayed, strive, targets};
use cantrip_oracle as oracle;

/// "Choose any number of target creatures you control. For each of them, create a token that's a copy of that creature, except it has
/// haste. Exile those tokens at the beginning of the next end step." (CR 608.2b, 707.2, 707.9a, 603.7a): one token for each creature
/// still a legal target, all created together, so each sees the others enter. Haste is part of what is copied: a copy of a token has it
/// too, but only the tokens created here are exiled.
fn copy_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let copies: Vec<_> = targets::legal_objects(g, item)
        .into_iter()
        .map(|creature| (g.copiable_values(creature).with_keyword(Keyword::Haste), item.controller))
        .collect();
    let tokens = g.create_token_copies_together(&copies)?;
    delayed::at_next_end_step_about(g, item, 0, &tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Strive — This spell costs {2}{R} more to cast for each target beyond the first." (CR 207.2c, 601.2f)
    own_cost_changes: &[|_, _, _, _, targets| strive::more_for_each_target_beyond_the_first(targets, mana("{2}{R}"))],
    spell: spell(&[targets::CREATURE_YOU_CONTROL.between(0, TargetSpec::ANY_NUMBER)], copy_each),
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile those tokens at the beginning of the next end step.")],
    ..oracle::TWINFLAME
};
