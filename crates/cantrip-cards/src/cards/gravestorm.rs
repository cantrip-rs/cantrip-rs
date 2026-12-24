use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, triggers};
use cantrip_oracle as oracle;

const EXILE_A_CARD: Question = Question::new(
    "ExileFromYourGraveyard",
    "exile a card from your graveyard?",
    "If you don't, its controller may draw a card.",
    "Exile a card",
    "Don't exile",
);

/// "At the beginning of your upkeep, target opponent may exile a card from their graveyard. If that player doesn't, you may
/// draw a card." (CR 608.2d, 118.12, 701.13a). The opponent with no card in their graveyard cannot exile one, so the choice is
/// not offered and it does not exile; you then get your draw.
fn offer(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let cards: Vec<ObjectId> = g.state().graveyard_cards(opponent).collect();
    if !cards.is_empty() && effects::ask_may(g, opponent, item.object, Purpose::Ask(&EXILE_A_CARD))? {
        let chosen = choose::select(g, opponent, item.object, Purpose::Exile, cards, select::cards(select::exactly(1)))?;
        g.exile_all(&chosen);
        return Ok(());
    }
    effects::may_draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        offer,
        "At the beginning of your upkeep, target opponent may exile a card from their graveyard. If that player doesn't, you may draw a card.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::GRAVESTORM
};
