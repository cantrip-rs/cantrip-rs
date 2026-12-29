use cantrip_api::*;
use cantrip_mechanics::{land_cards_in_graveyard, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a tapped token that's a copy of this creature if seven or more land cards are in your graveyard. Otherwise, create a tapped
/// 1/1 black Insect creature token with flying." (CR 608.2c, 707.2): the cards are counted as this resolves, no intervening "if" (CR
/// 603.4). The copy is of this creature as it last was if it has left the battlefield (CR 608.2h).
fn a_tapped_copy_or_insect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if land_cards_in_graveyard(g, item.controller) >= 7 {
        let values = g.copiable_values(item.object);
        g.create_token_copies_tapped(values, item.controller, 1, true)?;
    } else {
        let insect = g.card_id(&tokens::BLACK_FLYING_INSECT);
        g.create_tokens(insect, item.controller, 1, true)?;
    }
    Ok(())
}

/// Flying is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_SACRIFICE_A_LAND,
        a_tapped_copy_or_insect,
        "Whenever you sacrifice a land, create a tapped token that's a copy of this creature if seven or more land cards are in your graveyard. Otherwise, create a tapped 1/1 black Insect creature token with flying.",
    )],
    ..oracle::SCOURING_SWARM
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLACK_FLYING_INSECT];
