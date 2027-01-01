use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, effects, library, sacrifice_chosen, select, targets};
use cantrip_oracle as oracle;

/// "Target opponent sacrifices a creature of their choice, discards three cards, then loses 5 life. You return a creature card
/// from your graveyard to your hand, draw three cards, then gain 5 life." (CR 608.2c): each done in turn, as far as it can be.
/// The card returned is no target, and is chosen from the graveyard as it is by then.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    sacrifice_chosen(g, opponent, item.object, 1, |chars| chars.is(CardType::Creature))?;
    g.end_sentence();
    discard_chosen(g, opponent, item.object, 3)?;
    g.end_sentence();
    g.lose_life(opponent, 5);
    g.end_sentence();
    library::return_a_card_from_your_graveyard(g, item, select::creature_cards(select::as_many_as_can(1)))?;
    g.end_sentence();
    effects::draw(g, item, 3)?;
    g.end_sentence();
    effects::gain_life(g, item, 5)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], effect), ..oracle::CRUEL_ULTIMATUM };
