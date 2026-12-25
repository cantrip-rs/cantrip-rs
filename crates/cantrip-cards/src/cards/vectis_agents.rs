use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}{B}"),
        effects::this_gets_and_cant_be_blocked_this_turn::<-2, 0>,
        "{U}{B}: This creature gets -2/-0 until end of turn and can't be blocked this turn.",
    )],
    ..oracle::VECTIS_AGENTS
};
