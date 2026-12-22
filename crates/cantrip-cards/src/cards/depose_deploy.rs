use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects, targets, tokens};
use cantrip_oracle as oracle;

pub use cantrip_mechanics::tokens::THOPTER;

/// "Tap target creature. Draw a card." (CR 701.26a, 121.1): if the creature has become an illegal target, the spell does nothing
/// at all (CR 608.2b).
fn tap_it_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_targets(g, item)?;
    effects::draw(g, item, 1)
}

pub static DEPOSE: CardDef = CardDef { spell: spell(&[targets::CREATURE], tap_it_then_draw), ..oracle::DEPOSE };

/// "Create two 1/1 colorless Thopter artifact creature tokens with flying, then you gain 1 life for each creature you
/// control." (CR 111.1, 119.3): the tokens are made first, under your control (CR 608.2c, 111.2), and the life is counted
/// after they exist, so the two Thopters are counted (CR 608.2h).
fn create_two_thopters_then_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &THOPTER, 2)?;
    let creatures = creatures_you_control(g, item.controller) as i32;
    g.gain_life(item.controller, creatures);
    Ok(())
}

pub static DEPLOY: CardDef = CardDef {
    spell: spell(&[], create_two_thopters_then_gain_life),
    ..oracle::DEPLOY
};

pub static CARD: CardDef = CardDef { split: Some((&DEPOSE, &DEPLOY)), ..oracle::DEPOSE_DEPLOY };

pub static EXTRA: &[&CardDef] = &[&DEPOSE, &DEPLOY, &THOPTER];
