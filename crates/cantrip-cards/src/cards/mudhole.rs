use cantrip_api::*;
use cantrip_mechanics::graveyards;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player exiles all land cards from their graveyard." The target player's land cards in their graveyard, exiled
/// together; a target that is no longer legal exiles nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    graveyards::target_player_exiles_all_from_graveyard(g, item, |q, card| q.chars(card).is(CardType::Land))
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::MUDHOLE };
