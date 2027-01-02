use cantrip_api::*;
use cantrip_mechanics::{graveyards, kicker as kicked, triggers, your_turn};
use cantrip_oracle as oracle;

/// "You may cast it from your graveyard this turn." (CR 601.3b, 611.2a): for its costs, kicker among them, and only when a creature spell
/// may be cast. It is this card as it lies there now: once it has been cast, or has left, the permission is gone (CR 400.7).
fn may_cast_this_from_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if is_live(g, item.object) {
        g.allow_play(item.object, item.controller, PlayGrant { expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBlock]),
    kicker: kicker(mana("{2}{B}")),
    enters: Some(kicked::enters_with_plus_one_counters_if_kicked::<2>),
    abilities: &[triggered(
        triggers::LANDFALL,
        may_cast_this_from_your_graveyard,
        "Landfall — Whenever a land you control enters, if this card is in your graveyard and it's your turn, you may cast it from your graveyard this turn.",
    )
    .condition(|q, asker| graveyards::this_card_is_in_your_graveyard(q, asker) && your_turn(q, asker))
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::SKYCLAVE_SHADE
};
