use cantrip_api::*;
use cantrip_oracle as oracle;

/// "For each token you control, create a token that's a copy of that permanent." The tokens are found once, as the spell
/// resolves (CR 608.2c), before any copy exists - every token, not only creatures (the rulings); each copy is of its token's
/// copiable values (CR 111.3, 707.2: what created it said, a copy effect's included, never its counters, tapped status,
/// Auras or non-copy effects - the rulings), and they enter together as one event (CR 701.7a, 603.2c, 603.6a).
fn copy_each_token_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let tokens: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&t| g.obj(t).token).collect();
    let copies: Vec<(Copiable, PlayerId)> = tokens.into_iter().map(|t| (g.copiable_values(t), you)).collect();
    g.create_token_copies_together(&copies)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], copy_each_token_you_control), ..oracle::SECOND_HARVEST };
