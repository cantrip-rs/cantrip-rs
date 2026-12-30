use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

const FROM_GRAVEYARD: &str =
    "You may cast this creature from your graveyard by paying {B}{B} and sacrificing two creatures rather than paying its mana cost.";

pub static CARD: CardDef = CardDef {
    // An alternative cost (CR 118.9) of a permission to cast it from the graveyard (CR 601.3); no timing rule changes.
    ways: &[way(Cost { mana: mana("{B}{B}"), ..sacrifice(2, targets::filters::creature) }, ZoneKind::Graveyard, FROM_GRAVEYARD)],
    ..oracle::SCOURGE_OF_NEL_TOTH
};
