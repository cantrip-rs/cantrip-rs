use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Exile target creature. Create a Gold token." (CR 701.13a, 111.10c): the token is the spell's controller's, whoever controlled the
/// creature. With the target illegal the spell doesn't resolve and makes none (CR 608.2b).
fn exile_and_make_gold(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_first_target(g, item)?;
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::GOLD, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], exile_and_make_gold), ..oracle::GILD };

pub static EXTRA: &[&CardDef] = &[&tokens::GOLD];
