use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Battlefield", "put it onto the battlefield?", "", "Put it onto the battlefield", "Put it into your hand");

/// "Reveal cards from the top of your library until you reveal an Aura card. You may put that card onto the battlefield. If you
/// don't, put it into your hand. Put the rest on the bottom of your library in a random order." (CR 701.20a, 303.4f-g): an
/// Aura put onto the battlefield chooses what it enchants without targeting, and one with nothing it could enchant stays
/// where it is and goes to the hand (the ruling, 2023-09-01). With no Aura card the whole library is revealed.
fn find_an_aura(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (found, rest) = library::reveal_until(g, you, &|q, card| q.chars(card).has_subtype(Subtype::Aura));
    if let Some(card) = found {
        let entered = effects::ask_may_enter(g, you, item.object, &[(card, you)], Purpose::Ask(&ASK))? && {
            let permanent = g.put_onto_battlefield(card, you, false)?;
            g.is_on_battlefield(permanent)
        };
        if !entered {
            g.return_to_hand_revealed(&[card]);
        }
    }
    library::rest_to_bottom_in_random_order(g, you, &rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ATTACHED_CREATURE_ATTACKS_SUBJECT,
        find_an_aura,
        "Whenever enchanted creature attacks, reveal cards from the top of your library until you reveal an Aura card. You may put that card onto the battlefield. If you don't, put it into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::SONGBIRDS_BLESSING
};
