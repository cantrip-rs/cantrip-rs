use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Target creature card in your graveyard that was put there from the battlefield this turn" (CR 115.1, 400.7): the object in the
/// graveyard is the one that move made, so a card that went there on an earlier turn, or from anywhere else, is no target.
fn creature_card_put_there_from_the_battlefield_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if history::put_into_graveyard_from_battlefield_this_turn(q, asker.controller).contains(&id))
}

/// "Partner—Friends forever" (CR 702.124i) only lets a deck have two commanders: it does nothing in play.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}, {T}"),
        effects::return_first_target_to_battlefield_tapped,
        "{2}, {T}: Choose target creature card in your graveyard that was put there from the battlefield this turn. Return it to the battlefield tapped.",
    )
    .targets(&[target(creature_card_put_there_from_the_battlefield_this_turn)])],
    ..oracle::OTHELM_SIGARDIAN_OUTCAST
};
