use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Creature cards in your graveyard that were put there from the battlefield this turn" (CR 115.1, 400.7).
fn creature_card_put_there_from_the_battlefield_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature]) && history::was_put_there_from_battlefield_this_turn(q, t)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_card_put_there_from_the_battlefield_this_turn).between(0, 4)], effects::return_targets_to_battlefield),
    ..oracle::CONTINUE
};
