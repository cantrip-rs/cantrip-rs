use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Create two 1/1 white Spirit creature tokens with flying. You gain 2 life." (CR 111.1, 119.3)
fn create_two_white_flying_spirits_and_gain_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_white_flying_spirits::<2>(g, item)?;
    effects::gain_life(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_two_white_flying_spirits_and_gain_two),
    ..oracle::SPECTRAL_RESERVES
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
