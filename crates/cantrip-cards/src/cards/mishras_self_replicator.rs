use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

const PAY_TO_COPY: Question = Question::new(
    "PayToCopy",
    "pay {cost} to create a token that's a copy of {source}?",
    "One token, however much mana you have",
    "Pay {cost}",
    "Don't pay",
);

fn may_pay_to_copy_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY_TO_COPY)? {
        copy::create_token_copy_of_it(g, item, |_, copy| copy)?;
    }
    Ok(())
}

/// Historic: an artifact, a legendary or a Saga spell (CR 700.6). {1} is paid once for one token (CR 118.12), a copy of this creature, as
/// it last was if it has left (CR 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::HISTORIC_SPELL_YOU_CAST,
        may_pay_to_copy_this,
        "Whenever you cast a historic spell, you may pay {1}. If you do, create a token that's a copy of this creature. (Artifacts, legendaries, and Sagas are historic.)",
    )],
    ..oracle::MISHRAS_SELF_REPLICATOR
};
