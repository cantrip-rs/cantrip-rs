use cantrip_api::*;
use cantrip_mechanics::effects::may_draw_a_card;
use cantrip_mechanics::evolve;
use cantrip_mechanics::triggers::PLUS_ONE_COUNTER_PUT_ON_THIS;
use cantrip_oracle as oracle;

/// Evolve (CR 702.100a), and "Whenever a +1/+1 counter is put on this creature, you may draw a card" (CR 603.2c, 122.6, 603.5):
/// once for each +1/+1 counter put on it, by evolve or anything else, several at once or entered with each a trigger of its own,
/// whose "may" is asked as it resolves (the rulings).
pub static CARD: CardDef = CardDef {
    abilities: &[
        evolve::EVOLVE,
        triggered(PLUS_ONE_COUNTER_PUT_ON_THIS, may_draw_a_card, "Whenever a +1/+1 counter is put on this creature, you may draw a card."),
    ],
    ..oracle::FATHOM_MAGE
};
