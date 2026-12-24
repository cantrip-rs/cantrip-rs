use cantrip_api::*;
use cantrip_mechanics::{combat, delayed, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Create X tokens that are copies of it and that are tapped and attacking, where X is the number of creatures defending player
/// controls" (CR 508.4, 707.2, 608.2h): the defending player is the one Nacatl attacks, and X is counted as the ability resolves
/// (CR 608.2h). The tokens enter attacking as their controller chooses, were never declared as attackers, so "whenever attacks"
/// does not trigger for them (CR 508.4); each is a copy of Nacatl as it was, even if Nacatl has left.
fn copy_for_each_defending_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(defender) = g.defending_player(item.object) else { return Ok(()) };
    let count = g.permanents_of(defender).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).count();
    if count == 0 {
        return Ok(());
    }
    let values = g.copiable_values(item.object);
    let tokens = g.create_token_copies_attacking(values, you, count as u32, true, None)?;
    delayed::at_next_end_step_about(g, item, 0, &tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Can't be blocked by more than one creature" (CR 509.1b), with the requirement below: if able, exactly one blocks it.
    keywords: Keywords::of(&[Keyword::CantBeBlockedByMoreThanOne]),
    // "Must be blocked by exactly one creature if able" (CR 509.1c): any creature able to block it must, if one can.
    must_be_blocked: &[combat::this_must_be_blocked_if_able],
    abilities: &[triggered(
        THIS_ATTACKS,
        copy_for_each_defending_creature,
        "Whenever this creature attacks, create X tokens that are copies of it and that are tapped and attacking, where X is the number of creatures defending player controls. Exile the tokens at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile the tokens at the beginning of the next end step.")],
    ..oracle::NACATL_WAR_PRIDE
};
