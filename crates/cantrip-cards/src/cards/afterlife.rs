use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target creature. It can't be regenerated. Its controller creates a 1/1 white Spirit creature token with flying."
/// (CR 701.8, 701.19c, 111.1): the token is made under the destroyed creature's controller, whether or not it was destroyed.
fn afterlife(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_no_regen_and_its_controller_creates(g, item, &tokens::WHITE_FLYING_SPIRIT)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], afterlife),
    ..oracle::AFTERLIFE
};
