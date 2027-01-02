use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create two 1/1 white Soldier creature tokens with lifelink." (CR 111.1)
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SOLDIER_LIFELINK, 2).map(drop)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::SWORN_COMPANIONS };

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_LIFELINK];
