use cantrip_api::*;
use cantrip_oracle as oracle;

/// "All creatures can attack your opponents and planeswalkers your opponents control as though those creatures had haste" (CR 302.6,
/// 508.1a, 609.4): any creature, whoever controls it, attacking an opponent of this creature's controller or a planeswalker such
/// an opponent controls. A battle is neither, and an attack on this creature's controller is not helped.
fn attacks_an_opponent_or_their_planeswalker(q: &dyn Query, asker: &Asker, _: ObjectId, defender: Target) -> bool {
    let is_opponent = |player: PlayerId| q.state().opponents(asker.controller).any(|o| o == player);
    match defender {
        Target::Player(player) => is_opponent(player),
        Target::Object(id) => q.chars(id).is(CardType::Planeswalker) && is_opponent(q.controller(id)),
        _ => false,
    }
}

pub static CARD: CardDef = CardDef {
    attacks_as_though_haste: &[attacks_an_opponent_or_their_planeswalker],
    ..oracle::FRENZIED_SADDLEBRUTE
};
