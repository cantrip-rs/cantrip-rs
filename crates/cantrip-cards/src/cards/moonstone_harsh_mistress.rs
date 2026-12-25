use cantrip_api::*;
use cantrip_mechanics::hand::may_exile_discarded_card_to_play;
use cantrip_mechanics::triggers::YOU_DISCARD;
use cantrip_oracle as oracle;

const EXILE: Question = Question::new(
    "Exile",
    "exile that card from your graveyard?",
    "If you do, until the end of your next turn you may play it",
    "Exile it",
    "Leave it",
);

/// "You may exile that card from your graveyard. If you do, until the end of your next turn, you may play that card." The shared
/// step is `hand::may_exile_discarded_card_to_play`; this card's words are its question and its expiry.
fn exile_to_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_exile_discarded_card_to_play(g, item, &EXILE, Expiry::EndOfYourNextTurn)
}

/// Flying is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_DISCARD,
        exile_to_play,
        "Whenever you discard a card, you may exile that card from your graveyard. If you do, until the end of your next turn, you may play that card.",
    )],
    ..oracle::MOONSTONE_HARSH_MISTRESS
};
