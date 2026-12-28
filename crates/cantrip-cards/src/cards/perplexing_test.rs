use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Return all [creature tokens / nontoken creatures] to their owners' hands" (CR 111.1, 608.2): every one on the
/// battlefield, whoever controls it, moved together. A returned token ceases to exist as a state-based action (CR 704.5d).
fn return_creatures(g: &mut dyn Game, tokens: bool) {
    let creatures: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.obj(id).token == tokens).collect();
    g.return_to_hand(&creatures);
}

fn return_tokens(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    return_creatures(g, true);
    Ok(())
}

fn return_nontokens(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    return_creatures(g, false);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(return_tokens, "Return all creature tokens to their owners' hands."),
    mode(return_nontokens, "Return all nontoken creatures to their owners' hands."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::PERPLEXING_TEST };
