use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Create X 2/2 white Cat creature tokens. Shuffle White Sun's Zenith into its owner's library." (CR 107.3a, 701.24a): the
/// library is shuffled with X of 0 too; a spell that doesn't resolve goes to the graveyard (the ruling).
fn cats_then_shuffle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::CAT_2_2, item.x)?;
    g.end_sentence();
    effects::shuffle_this_into_its_owners_library(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], cats_then_shuffle), ..oracle::WHITE_SUNS_ZENITH };

pub static EXTRA: &[&CardDef] = &[&tokens::CAT_2_2];
