use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Exile target card from a graveyard. Create a 1/1 white and black Spirit creature token with flying." (CR 701.13a, 701.7,
/// 608.2c): two sentences; with the only target illegal the spell doesn't resolve and no token is made (CR 608.2b).
fn exile_and_create(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_first_target(g, item)?;
    g.end_sentence();
    tokens::create_a_white_and_black_spirit(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CARD_IN_A_GRAVEYARD], exile_and_create), ..oracle::BECKON_APPARITION };

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_BLACK_FLYING_SPIRIT];
