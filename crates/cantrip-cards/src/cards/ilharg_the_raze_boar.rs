use cantrip_api::*;
use cantrip_mechanics::combat::choose_attack_target;
use cantrip_mechanics::{choose, delayed, library, select, triggers};
use cantrip_oracle as oracle;

/// "You may put a creature card from your hand onto the battlefield tapped and attacking" (CR 508.4, 608.2d): the creature
/// card is chosen from the whole hand, none chosen being declining. It attacks the player or planeswalker the controller
/// chooses; with no attack target it is put onto the battlefield tapped and is not attacking. Its return at the beginning
/// of the next end step is set up about that card (CR 603.7c).
fn put_creature_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let rule = Selection::of(select::up_to(1), &[select::CREATURE]).called("creature");
    let Some(&card) = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, hand, rule)?.first() else {
        return Ok(());
    };
    // Entering the battlefield makes a new object (CR 400.7): the return is about the object that entered, not the card in hand.
    let entered = match choose_attack_target(g, you, item.object)? {
        Some(defender) => g.put_onto_battlefield_attacking(card, you, defender, &[])?,
        None => g.put_onto_battlefield(card, you, true)?,
    };
    // A card exiled instead of entering (Containment Priest, CR 614.1a) has made no creature to return.
    if g.is_on_battlefield(entered) {
        delayed::at_next_end_step_about(g, item, 0, &[entered]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            put_creature_attacking,
            "Whenever Ilharg attacks, you may put a creature card from your hand onto the battlefield tapped and attacking. Return that creature to your hand at the beginning of the next end step.",
        ),
        triggered(
            triggers::THIS_DIES_OR_IS_EXILED,
            |g, item| library::may_put_what_this_became_into_library(g, item, LibraryPlace::FromTop(2)).map(drop),
            "When Ilharg dies or is put into exile from the battlefield, you may put it into its owner's library third from the top.",
        ),
    ],
    delayed: &[delayed_trigger(delayed::return_carried_to_hand, "Return that creature to your hand.")],
    ..oracle::ILHARG_THE_RAZE_BOAR
};
