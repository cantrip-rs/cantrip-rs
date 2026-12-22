use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// The Adventure, Forktail Sweep: "deals 1 damage to each creature you don't control." (CR 120.3)
fn forktail_sweep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_opponents_control(g, item, 1);
    Ok(())
}

pub static FORKTAIL_SWEEP_CARD: CardDef = CardDef {
    spell: spell(&[], forktail_sweep),
    ..oracle::FORKTAIL_SWEEP
};

pub static CARD: CardDef = CardDef {
    adventure: Some(&FORKTAIL_SWEEP_CARD),
    ..oracle::FANG_DRAGON
};

pub static EXTRA: &[&CardDef] = &[&FORKTAIL_SWEEP_CARD];
