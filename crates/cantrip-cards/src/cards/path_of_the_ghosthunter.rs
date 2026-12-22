use cantrip_api::*;
use cantrip_mechanics::{tokens, vote};
use cantrip_oracle as oracle;

/// "Create X 1/1 white Spirit creature tokens with flying. Will of the Planeswalkers."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WHITE_FLYING_SPIRIT, item.x)?;
    vote::planeswalk_or_chaos(g, item, &CARD)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), labels: &["planeswalk", "chaos"], ..oracle::PATH_OF_THE_GHOSTHUNTER };

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
