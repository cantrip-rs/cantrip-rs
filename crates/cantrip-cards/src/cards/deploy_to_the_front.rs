use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create X 1/1 white Soldier creature tokens, where X is the number of creatures on the battlefield." (CR 111.1, 107.3a): X is
/// counted as the spell resolves, every creature on the battlefield whoever controls it; the tokens are not yet among them.
fn create_one_soldier_for_each_creature_on_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.state().battlefield().iter().filter(|&&id| g.chars(id).is(CardType::Creature)).count() as u32;
    tokens::create(g, item.controller, &tokens::SOLDIER, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_one_soldier_for_each_creature_on_the_battlefield), ..oracle::DEPLOY_TO_THE_FRONT };

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
