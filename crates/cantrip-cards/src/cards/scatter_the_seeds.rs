use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create three 1/1 green Saproling creature tokens." (CR 111.1): three `tokens::SAPROLING` under the spell's controller.
fn create_three_saprolings(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SAPROLING, 3).map(drop)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_three_saprolings),
    ..oracle::SCATTER_THE_SEEDS
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
