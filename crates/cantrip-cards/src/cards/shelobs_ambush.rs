use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+2 and gains deathtouch until end of turn. Create a Food token." With its one target illegal the
/// whole spell does nothing (CR 608.2b), so no Food is made; otherwise both instructions are followed in order (CR 608.2c).
fn shelobs_ambush(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::targets_get_and_gain(g, item, 1, 2, Keyword::Deathtouch)?;
    tokens::create_a_food_token(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], shelobs_ambush), ..oracle::SHELOBS_AMBUSH };
