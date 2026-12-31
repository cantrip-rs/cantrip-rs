use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Destroy all tokens." (CR 700.2a, 701.8a, 111.1): the tokens on the battlefield as this resolves.
fn destroy_all_tokens(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let battlefield: Vec<ObjectId> = g.state().battlefield().to_vec();
    let mut doomed = Vec::new();
    for id in battlefield {
        if g.obj(id).token {
            doomed.push(id);
        }
    }
    g.destroy_all(&doomed);
    Ok(())
}

/// "Destroy all nonland, nontoken permanents." (CR 700.2a, 701.8a, 205.2a): a land or a token is kept; anything else is destroyed.
fn destroy_all_nonland_nontoken_permanents(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let battlefield: Vec<ObjectId> = g.state().battlefield().to_vec();
    let mut doomed = Vec::new();
    for id in battlefield {
        if !g.obj(id).token && !g.chars(id).is(CardType::Land) {
            doomed.push(id);
        }
    }
    g.destroy_all(&doomed);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(destroy_all_tokens, "Destroy all tokens."),
    mode(destroy_all_nonland_nontoken_permanents, "Destroy all nonland, nontoken permanents."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CRISIS_OF_CONSCIENCE };
