use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "As long as you've surveilled this turn" (CR 701.25a): the controller of this creature has completed a surveil this turn.
/// A surveil of zero never happens (CR 701.25c), and a scry is not a surveil, so neither the history of scries nor the
/// `scried_or_surveilled_this_turn` query is used.
fn you_have_surveilled_this_turn_itself(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && {
        let you = view.state().obj(source).controller;
        view.history().any(EventQuery::kind(EventMask::SURVEILLED).player(you).this_turn())
    }
}

/// "... has deathtouch and "[the card's first delayed ability]"" (CR 613.1f): both are given by one static ability.
fn deathtouch_and_the_draw(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_deathtouch(view, source, chars);
    statics::grant_delayed_ability(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        |g, item| effects::draw(g, item, 1),
        "Whenever this creature deals combat damage to a player, you draw a card.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        you_have_surveilled_this_turn_itself,
        deathtouch_and_the_draw,
        "As long as you've surveilled this turn, this creature has deathtouch and \"Whenever this creature deals combat damage to a player, you draw a card.\"",
    )],
    ..oracle::DARKBLADE_AGENT
};
