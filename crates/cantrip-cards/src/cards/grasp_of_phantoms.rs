use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::put_first_target_on_top_of_library),
    ways: &[flashback::way(cost("{7}{U}"), "Flashback {7}{U}")],
    ..oracle::GRASP_OF_PHANTOMS
};
