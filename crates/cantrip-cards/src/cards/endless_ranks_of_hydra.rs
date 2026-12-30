use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "PayToReturnThisCard",
    "pay {1}{B} to return this card from your graveyard to your hand?",
    "Chosen as your commander enters or attacks",
    "Pay {1}{B}",
    "Don't",
);

/// "For each opponent, you create a 2/1 black Villain creature token with menace" (CR 111.1): one for each opponent of this spell's
/// controller, as it resolves.
fn a_villain_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = g.state().opponents(item.controller).count() as u32;
    tokens::create(g, item.controller, &tokens::VILLAIN_2_1_BLACK_MENACE, opponents)?;
    Ok(())
}

/// "You may pay {1}{B}. If you do, return this card from your graveyard to your hand" (CR 118.12): the payment is asked as the
/// ability resolves, and the card is returned only if it is paid (CR 400.3, this card in its owner's graveyard).
fn pay_to_return_this_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let asker = g.item_asker(item, item.controller);
    if g.may_pay(asker, item.object, cost("{1}{B}"), &ASK)? {
        effects::return_this_to_hand(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], a_villain_for_each_opponent),
    abilities: &[triggered(
        triggers::YOUR_COMMANDER_ENTERS_OR_ATTACKS,
        pay_to_return_this_card,
        "Whenever your commander enters or attacks, you may pay {1}{B}. If you do, return this card from your graveyard to your hand.",
    )
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::ENDLESS_RANKS_OF_HYDRA
};

pub static EXTRA: &[&CardDef] = &[&tokens::VILLAIN_2_1_BLACK_MENACE];
