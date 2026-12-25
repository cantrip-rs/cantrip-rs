use cantrip_api::*;
use cantrip_mechanics::hand::may_exile_discarded_card_to_play;
use cantrip_mechanics::triggers::YOU_DISCARD;
use cantrip_oracle as oracle;

const EXILE: Question = Question::new(
    "Exile",
    "exile that card from your graveyard?",
    "If you do, you may play it this turn",
    "Exile it",
    "Leave it",
);

/// "Whenever you discard a card, you may exile that card from your graveyard. If you do, you may play that card this turn." The
/// shared step is `hand::may_exile_discarded_card_to_play`; this card's words are its question and its expiry (this turn).
fn exile_to_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_exile_discarded_card_to_play(g, item, &EXILE, Expiry::EndOfTurn)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_DISCARD,
        exile_to_play,
        "Whenever you discard a card, you may exile that card from your graveyard. If you do, you may play that card this turn.",
    )],
    ..oracle::CONTAINMENT_CONSTRUCT
};
