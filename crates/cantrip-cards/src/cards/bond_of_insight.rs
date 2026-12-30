use cantrip_api::*;
use cantrip_mechanics::{effects, library, select};
use cantrip_oracle as oracle;

/// "Each player mills four cards. Return up to two instant and/or sorcery cards from your graveyard to your hand. Exile Bond of
/// Insight." (CR 701.17a, 608.2c-d): the cards returned are no targets; they are chosen once the mill is done, so a card just
/// milled may be one of them.
fn each_player_mills_four_return_up_to_two_and_exile_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_player_mills::<4>(g, item)?;
    g.end_sentence();
    library::return_a_card_from_your_graveyard(g, item, select::instant_or_sorcery_cards(select::up_to(2)))?;
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], each_player_mills_four_return_up_to_two_and_exile_this), ..oracle::BOND_OF_INSIGHT };
