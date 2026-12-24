use cantrip_api::*;
use cantrip_mechanics::goad;
use cantrip_oracle as oracle;

/// "Goad all creatures you don't control." (CR 701.15a): the shared `goad::goad_each_opposing_creature`; the caster's own
/// creatures are not goaded.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], goad::goad_each_opposing_creature),
    ..oracle::DISRUPT_DECORUM
};
