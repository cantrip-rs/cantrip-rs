use cantrip_api::*;
use cantrip_mechanics::{history, tokens, triggers::EACH_END_STEP};
use cantrip_oracle as oracle;

/// "At the beginning of each end step, create X 1/1 white Spirit creature tokens with flying, where X is the number of tokens you
/// created this turn." (CR 608.2h, 111.2): every token you created this turn, of any kind, counted as the ability resolves,
/// whatever has happened to it since (the 2020-11-10 rulings); `history::tokens_created_this_turn`.
fn spirits_for_your_tokens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = history::tokens_created_this_turn(g, item.controller);
    tokens::create(g, item.controller, &tokens::WHITE_FLYING_SPIRIT, n as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EACH_END_STEP,
        spirits_for_your_tokens,
        "At the beginning of each end step, create X 1/1 white Spirit creature tokens with flying, where X is the number of tokens you created this turn.",
    )],
    ..oracle::THALISSE_REVERENT_MEDIUM
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
