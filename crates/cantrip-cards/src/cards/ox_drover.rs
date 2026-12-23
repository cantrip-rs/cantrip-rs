use cantrip_api::*;
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::triggers::THIS_ENTERS_OR_ATTACKS;
use cantrip_mechanics::{combat, targets, tokens};
use cantrip_oracle as oracle;

/// The 2/4 white Ox token: the Ox of tokens::OX with four toughness (Ox Drover's token is not the 2/2 one).
pub static OX_TOKEN: CardDef = CardDef { toughness: Some(4), ..tokens::OX };

/// "Target opponent creates a 2/4 white Ox creature token and you draw a card" (CR 111.2): the token is the opponent's. With
/// that opponent an illegal target nothing happens, your draw included (CR 608.2b).
fn opponent_creates_an_ox_and_you_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    tokens::create(g, opponent, &OX_TOKEN, 1)?;
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS_OR_ATTACKS,
        opponent_creates_an_ox_and_you_draw,
        "Whenever this creature enters or attacks, target opponent creates a 2/4 white Ox creature token and you draw a card.",
    )
    .targets(&[targets::OPPONENT])],
    block_rules: &[combat::cant_be_blocked_by_subtype::<{ sub(Subtype::Ox) }>],
    ..oracle::OX_DROVER
};

pub static EXTRA: &[&CardDef] = &[&OX_TOKEN];
