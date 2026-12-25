use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Permanent cards in graveyards that were put there from the battlefield this turn" (CR 115.1, 110.4a, 400.7), whoever's.
fn permanent_card_put_there_from_the_battlefield_this_turn(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &targets::PERMANENT_CARD_TYPES) && history::was_put_there_from_battlefield_this_turn(q, t)
}

/// "Return them to the battlefield tapped under their owners' control. You draw a card for each opponent who controls one or more of
/// those permanents": counted once they have entered (CR 608.2h), once for each opponent however many of them that player controls.
fn return_them_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let returned = effects::return_targets_to_battlefield_tapped_under_their_owners(g, item)?;
    let theirs = g.state().opponents(item.controller).filter(|&player| returned.iter().any(|&id| g.obj(id).controller == player)).count();
    g.draw(item.controller, theirs as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(permanent_card_put_there_from_the_battlefield_this_turn).between(0, 3)], return_them_and_draw),
    ..oracle::SUDDEN_SALVATION
};
