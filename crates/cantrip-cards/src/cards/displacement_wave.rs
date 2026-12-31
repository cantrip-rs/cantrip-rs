use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Return all nonland permanents with mana value X or less to their owners' hands." (CR 107.3a, 202.3, 400.3): every nonland
/// permanent on the battlefield whose mana value is no more than the announced X, returned together. A token that copies nothing
/// has mana value 0 (the ruling), as has a permanent whose {X} counts as 0 (CR 202.3e).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let returned: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| !g.chars(id).is(CardType::Land) && g.mana_value(id) <= item.x)
        .collect();
    g.return_to_hand(&returned);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::DISPLACEMENT_WAVE };
