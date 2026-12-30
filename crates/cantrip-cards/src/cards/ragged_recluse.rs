use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "If you discarded a card this turn" (CR 603.4): the intervening "if" of the end step trigger, asked as the ability's controller.
fn you_discarded_a_card_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    history::cards_discarded_this_turn(q, asker.controller) > 0
}

/// Odious Witch, the back face.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::defending_player_loses_life_you_gain_life::<1>,
        "Whenever this creature attacks, defending player loses 1 life and you gain 1 life.",
    )],
    ..oracle::ODIOUS_WITCH
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::transform_self,
        "At the beginning of your end step, if you discarded a card this turn, transform this creature.",
    )
    .condition(you_discarded_a_card_this_turn)],
    back: Some(&BACK),
    ..oracle::RAGGED_RECLUSE
};
