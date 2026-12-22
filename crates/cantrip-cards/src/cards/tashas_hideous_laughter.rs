use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Each opponent exiles cards from the top of their library until that player has exiled cards with total mana value 20 or
/// greater": each opponent in turn order (CR 101.4) exiles theirs, each with a total of their own
/// (`library::exile_until_total_mana_value`).
fn exile_to_twenty(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    for opponent in opponents {
        library::exile_until_total_mana_value(g, opponent, 20);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_to_twenty),
    ..oracle::TASHAS_HIDEOUS_LAUGHTER
};
