use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{choose, hand, targets};
use cantrip_oracle as oracle;

/// "Target opponent reveals their hand. You choose an artifact or creature card from it, then choose an artifact or creature card
/// from their graveyard. Exile the chosen cards." (CR 701.20a, 608.2c, 701.13a): each choice must be made where a card allows it
/// (the rulings), and the chosen cards are exiled together.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let mut chosen = hand::choose_from_revealed_hand_of_kind(g, item, opponent, Purpose::Exile, "artifact or creature", |q, c| {
        let chars = q.chars(c);
        chars.is(CardType::Artifact) || chars.is(CardType::Creature)
    })?;
    let buried: Vec<ObjectId> = g.state().graveyard_cards(opponent).collect();
    let rule = Selection::of(select::as_many_as_can(1), &[select::ARTIFACT_OR_CREATURE]).called("artifact or creature");
    chosen.extend(choose::select(g, item.controller, item.object, Purpose::Exile, buried, rule)?);
    g.exile_all(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], effect), ..oracle::DREAMS_OF_STEEL_AND_OIL };
