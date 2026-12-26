use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::{self, filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        // One X for the whole cost (CR 107.3a, 602.2b): the mana, and the number of cards exiled.
        cost("{X}").and(TAP).and(measured(&pay::chosen::EXILE_FROM_GRAVEYARD, filters::any)),
        effects::target_creature_gets_x_times::<-1, -1>,
        "{X}, {T}, Exile X cards from your graveyard: Target creature gets -X/-X until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::NECROPOLIS_FIEND
};
