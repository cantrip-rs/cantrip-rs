use cantrip_api::*;
use cantrip_mechanics::{statics::attacks_you_or_your_planeswalker, tokens, triggers};
use cantrip_oracle as oracle;

/// "Each opponent must attack you or a planeswalker you control with at least one creature each combat if able." (CR 508.1d): one
/// requirement on the attacking opponent's declaration, whichever creature obeys it.
fn opponents_must_attack_you_or_your_planeswalker(q: &dyn Query, asker: &Asker, attacking: PlayerId, target: Target) -> bool {
    q.state().opponents(asker.controller).any(|p| p == attacking) && attacks_you_or_your_planeswalker(q, asker, target)
}

pub static CARD: CardDef = CardDef {
    attack_demands: &[opponents_must_attack_you_or_your_planeswalker],
    abilities: &[triggered(triggers::YOUR_END_STEP, tokens::create_a_treasure, "At the beginning of your end step, create a Treasure token.")],
    ..oracle::TROVE_OF_TEMPTATION
};

/// The tokens this card creates.
pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
