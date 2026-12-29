use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Return all cards from your graveyard to your hand. Exile Praetor's Counsel. You have no maximum hand size for the rest of
/// the game." (CR 400.3, 402.2, 608.2c): the cards there as it resolves, which the spell itself, still on the stack, is not
/// among. The rule is the player's, so it outlasts the spell.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = g.state().graveyard_cards(item.controller).collect();
    g.return_to_hand(&cards);
    g.end_sentence();
    g.exile(item.object);
    g.end_sentence();
    g.add_player_effect(item.controller, item.object, EffectKind::MaximumHandSize(None), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::PRAETORS_COUNSEL };
