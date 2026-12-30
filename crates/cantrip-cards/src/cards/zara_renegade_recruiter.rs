use cantrip_api::*;
use cantrip_mechanics::combat::{choose_among, player_or_their_planeswalkers};
use cantrip_mechanics::{delayed, hand, select, triggers};
use cantrip_oracle as oracle;

/// "Look at defending player's hand. You may put a creature card from it onto the battlefield under your control tapped and
/// attacking that player or a planeswalker they control. Return that creature to its owner's hand at the beginning of the next
/// end step." (CR 508.5, 701.20e, 608.2d, 508.4, 603.7): the defending player is the one Zara attacked, or the controller of the
/// planeswalker it attacked. The creature was never declared as an attacker (the ruling), and only the object that entered is
/// returned (CR 603.7c), none if the card went elsewhere instead (CR 614.1a).
fn recruit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defending) = g.defending_player(item.object) else { return Ok(()) };
    let rule = Selection::of(select::up_to(1), &[select::CREATURE]).called("creature");
    let Some(card) = hand::look_and_may_choose(g, item, defending, Purpose::PutOntoBattlefield, rule)? else { return Ok(()) };
    let defenders = player_or_their_planeswalkers(g, defending);
    let Some(defender) = choose_among(g, item.controller, item.object, &defenders)? else { return Ok(()) };
    let entered = g.put_onto_battlefield_attacking(card, item.controller, defender, &[])?;
    if g.is_on_battlefield(entered) {
        delayed::at_next_end_step_about(g, item, 0, &[entered]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        recruit,
        "Whenever Zara attacks, look at defending player's hand. You may put a creature card from it onto the battlefield under your control tapped and attacking that player or a planeswalker they control. Return that creature to its owner's hand at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::return_carried_to_hand, "Return that creature to its owner's hand at the beginning of the next end step.")],
    ..oracle::ZARA_RENEGADE_RECRUITER
};
