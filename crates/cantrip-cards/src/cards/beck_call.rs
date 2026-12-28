use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static BECK: CardDef = CardDef {
    spell: spell(&[], delayed::this_turn_0),
    delayed: &[triggered(triggers::CREATURE_ENTERS, effects::may_draw_a_card, "Whenever a creature enters this turn, you may draw a card.")],
    ..oracle::BECK
};

/// "Create four 1/1 white Bird creature tokens with flying." (CR 111.1, 701.7a).
fn call(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BIRD, 4)?;
    Ok(())
}

pub static CALL: CardDef = CardDef { spell: spell(&[], call), ..oracle::CALL };

pub static CARD: CardDef = CardDef { split: Some((&BECK, &CALL)), fuse: true, ..oracle::BECK_CALL };

pub static EXTRA: &[&CardDef] = &[&BECK, &CALL, &tokens::BIRD];
